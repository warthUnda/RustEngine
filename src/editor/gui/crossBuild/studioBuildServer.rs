#![allow(dead_code)]

use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use crate::{
    coreSystems::systems::ecs::{
        ecsConfigs::MAX_ENTITIES,
        ecsDataLayout::ecsLayout::{Direction, EcsBitfield, Position, Rotation, Size, Visual},
        ecsStorage,
    },
    editor::{
        gui::crossBuild::jsonShema::parse_parts_schema,
        levelData::levelStorage::{self, LevelPart},
    },
};

pub const STUDIO_BUILD_ADDR: &str = "127.0.0.1:8080";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StudioBuildStatus {
    pub last_applied_count: usize,
    pub total_syncs: u64,
    pub last_error: Option<String>,
}

/// Replaces everything inside `ecsStorage` with the entities parsed from `raw_json`.
/// Only populates ECS data without adding extra gameplay or script behavior.
pub fn replace_ecs_from_json(raw_json: &str) -> Result<usize, String> {
    let parts = parse_parts_schema(raw_json)?;

    // Canonical lock order: setting -> position -> orientation -> direction -> visual -> size.
    let mut settings = ecsStorage::setting.lock().unwrap();
    let mut positions = ecsStorage::position.lock().unwrap();
    let mut orientations = ecsStorage::orientation.lock().unwrap();
    let mut directions = ecsStorage::direction.lock().unwrap();
    let mut visuals = ecsStorage::visual.lock().unwrap();
    let mut sizes = ecsStorage::size.lock().unwrap();

    for slot in settings.iter_mut() {
        slot.bits = EcsBitfield::NONE;
    }
    positions.fill(Position::default());
    orientations.fill(Rotation::default());
    directions.fill(Direction::default());
    visuals.fill(Visual::default());
    sizes.fill(Size::default());

    let mut applied = 0usize;
    let mut level_parts = Vec::with_capacity(parts.len());
    for part in parts {
        if part.id >= MAX_ENTITIES {
            continue;
        }
        settings[part.id].bits = part.bits;
        positions[part.id] = part.position;
        orientations[part.id] = part.orientation;
        directions[part.id] = part.direction;
        visuals[part.id] = part.visual;
        sizes[part.id] = part.size;

        let shape_id = (part.bits & EcsBitfield::SHAPE_MASK) >> EcsBitfield::SHAPE_SHIFT;
        level_parts.push(LevelPart {
            name: format!("Studio Part {}", part.id),
            shape_id,
            position: part.position,
            orientation: part.orientation,
            direction: part.direction,
            visual: part.visual,
            size: part.size,
            flags: part.bits & !EcsBitfield::SHAPE_MASK,
        });
        applied += 1;
    }

    drop((settings, positions, orientations, directions, visuals, sizes));
    levelStorage::replace_all(level_parts);

    Ok(applied)
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn parse_content_length(headers: &str) -> usize {
    for line in headers.lines() {
        if let Some((name, val)) = line.split_once(':')
            && name.trim().eq_ignore_ascii_case("content-length")
            && let Ok(len) = val.trim().parse::<usize>()
        {
            return len;
        }
    }
    0
}

fn write_http_response(stream: &mut TcpStream, code: &str, body: &str) {
    let resp = format!(
        "HTTP/1.1 {code}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

fn handle_client(mut stream: TcpStream, status: &Mutex<StudioBuildStatus>) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));

    let mut buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 2048];
    let mut header_end = None;

    while let Ok(n) = stream.read(&mut tmp) {
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        header_end = find_header_end(&buf);
        if header_end.is_some() || buf.len() > 4 * 1024 * 1024 {
            break;
        }
    }

    let is_http = buf.starts_with(b"POST ")
        || buf.starts_with(b"PUT ")
        || buf.starts_with(b"GET ")
        || buf.starts_with(b"OPTIONS ");

    let raw_body = if is_http {
        let Some(end) = header_end else {
            write_http_response(&mut stream, "400 Bad Request", r#"{"error":"malformed http"}"#);
            return;
        };
        let header_str = String::from_utf8_lossy(&buf[..end]).into_owned();
        if header_str.starts_with("GET ") || header_str.starts_with("OPTIONS ") {
            write_http_response(&mut stream, "200 OK", r#"{"status":"listening","port":8080}"#);
            return;
        }
        let content_len = parse_content_length(&header_str);
        let body_start = end + 4;
        while buf.len().saturating_sub(body_start) < content_len {
            match stream.read(&mut tmp) {
                Ok(0) | Err(_) => break,
                Ok(n) => buf.extend_from_slice(&tmp[..n]),
            }
        }
        String::from_utf8_lossy(&buf[body_start..]).into_owned()
    } else {
        while let Ok(n) = stream.read(&mut tmp) {
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&tmp[..n]);
        }
        String::from_utf8_lossy(&buf).into_owned()
    };

    match replace_ecs_from_json(raw_body.trim()) {
        Ok(count) => {
            let mut st = status.lock().unwrap();
            st.last_applied_count = count;
            st.total_syncs += 1;
            st.last_error = None;
            if is_http {
                write_http_response(&mut stream, "200 OK", &format!(r#"{{"ok":true,"count":{count}}}"#));
            }
        }
        Err(err) => {
            let mut st = status.lock().unwrap();
            st.last_error = Some(err.clone());
            if is_http {
                write_http_response(
                    &mut stream,
                    "400 Bad Request",
                    &format!(r#"{{"ok":false,"error":"{}"}}"#, err.replace('"', "'")),
                );
            }
        }
    }
}

/// Localhost listener that receives JSON tables and replaces ECS state on port `8080`.
pub struct StudioBuildServer {
    addr: SocketAddr,
    stop_flag: Arc<AtomicBool>,
    status: Arc<Mutex<StudioBuildStatus>>,
    worker: Option<JoinHandle<()>>,
}

impl StudioBuildServer {
    pub fn start_default() -> Result<Self, String> {
        Self::bind(STUDIO_BUILD_ADDR)
    }

    pub fn bind(addr: &str) -> Result<Self, String> {
        let listener =
            TcpListener::bind(addr).map_err(|e| format!("Failed to bind {addr}: {e}"))?;
        listener
            .set_nonblocking(true)
            .map_err(|e| format!("Failed to configure listener on {addr}: {e}"))?;
        let local_addr = listener
            .local_addr()
            .map_err(|e| format!("Failed to read bound address: {e}"))?;

        let stop_flag = Arc::new(AtomicBool::new(false));
        let status = Arc::new(Mutex::new(StudioBuildStatus::default()));
        let stop_ref = Arc::clone(&stop_flag);
        let status_ref = Arc::clone(&status);

        let worker = thread::spawn(move || {
            while !stop_ref.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => handle_client(stream, &status_ref),
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(15));
                    }
                    Err(_) => break,
                }
            }
        });

        Ok(Self {
            addr: local_addr,
            stop_flag,
            status,
            worker: Some(worker),
        })
    }

    pub fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    pub fn status(&self) -> StudioBuildStatus {
        self.status.lock().unwrap().clone()
    }

    pub fn stop(mut self) {
        self.shutdown();
    }

    fn shutdown(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for StudioBuildServer {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coreSystems::systems::ecs::ecsComponents::{positionComponent, settingComponent};

    #[test]
    fn invalid_json_preserves_existing_ecs_state() {
        let _guard = ecsStorage::ECS_TEST_LOCK.lock().unwrap();
        let id = 40;
        positionComponent::add(id, Position { x: 3.0, y: 4.0, z: -5.0 });
        settingComponent::add_flag(id, EcsBitfield::ACTIVE | EcsBitfield::RENDERABLE);

        assert!(replace_ecs_from_json("{invalid").is_err());
        assert_eq!(positionComponent::get(id), Some(Position { x: 3.0, y: 4.0, z: -5.0 }));

        positionComponent::remove(id);
        settingComponent::clear(id);
    }

    #[test]
    fn rejects_non_parts_schema_payloads() {
        let _guard = ecsStorage::ECS_TEST_LOCK.lock().unwrap();
        use crate::editor::gui::crossBuild::jsonShema::parse_parts_schema;

        assert!(parse_parts_schema("[]").is_err());
        assert!(parse_parts_schema("{}").is_err());
        assert!(replace_ecs_from_json("[]").is_err());
        assert!(replace_ecs_from_json(r#"{"0":{}}"#).is_err());
    }

    #[test]
    fn replace_ecs_from_json_applies_and_resets_size() {
        let _guard = ecsStorage::ECS_TEST_LOCK.lock().unwrap();
        use crate::coreSystems::systems::ecs::{
            ecsComponents::sizeComponent,
            ecsDataLayout::ecsLayout::Size,
        };

        let json = r#"{"parts":[{"id":5,"size":[2.0,4.0,6.0]},{"id":6}]}"#;
        let count = replace_ecs_from_json(json).expect("valid json");
        assert_eq!(count, 2);
        assert_eq!(sizeComponent::get(5), Some(Size { x: 2.0, y: 4.0, z: 6.0 }));
        assert_eq!(sizeComponent::get(6), None);
        assert_eq!(ecsStorage::size.lock().unwrap()[6], Size { x: 1.0, y: 1.0, z: 1.0 });

        sizeComponent::remove(5);
        settingComponent::clear(5);
        settingComponent::clear(6);
    }

    #[test]
    fn studio_build_persists_across_play_and_stop_level_apply() {
        let _guard = ecsStorage::ECS_TEST_LOCK.lock().unwrap();
        use crate::{
            coreSystems::{
                model::verticeInfo::SHAPE_SPHERE,
                systems::ecs::ecsComponents::{sizeComponent, visualComponent},
            },
            editor::levelData::{levelApplier, levelStorage},
        };

        // Start with the default starter level (Starter Cube + Starter Sphere).
        levelStorage::clear();
        levelStorage::init_default_level();
        levelApplier::apply_level_to_ecs();

        // Receive a Roblox Studio build over port 8080 JSON payload.
        let json = r#"{"parts":[{"id":0,"shape":"sphere","position":[4.0,5.0,-6.0],"size":[3.0,2.0,1.0],"visual":[12,34,56]}]}"#;
        let count = replace_ecs_from_json(json).expect("valid studio json");
        assert_eq!(count, 1);

        // Clicking Play / Stop calls `apply_level_to_ecs()`, which must keep the Studio build.
        let applied = levelApplier::apply_level_to_ecs();
        assert_eq!(applied, 1);
        assert_eq!(
            positionComponent::get(0),
            Some(Position { x: 4.0, y: 5.0, z: -6.0 })
        );
        assert_eq!(
            sizeComponent::get(0),
            Some(Size { x: 3.0, y: 2.0, z: 1.0 })
        );
        assert_eq!(
            visualComponent::get(0),
            Some(Visual { r: 12, g: 34, b: 56 })
        );
        assert_eq!(settingComponent::get_shape(0), Some(SHAPE_SPHERE));
        // The old second starter part must no longer exist.
        assert_eq!(positionComponent::get(1), None);

        levelStorage::clear();
        levelApplier::clear_ecs();
    }
}
