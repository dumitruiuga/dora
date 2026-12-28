use crate::model::*;
use serde_json::Value;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

const SOCKET: &str = "/var/run/docker.sock";

fn http_request_timeout(method: &str, path: &str, body: Option<&str>, timeout_secs: u64) -> Option<(u16, Vec<u8>)> {
    let mut stream = UnixStream::connect(SOCKET).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(timeout_secs))).ok()?;
    stream.set_write_timeout(Some(Duration::from_secs(timeout_secs))).ok()?;
    let mut req = format!("{} {} HTTP/1.1\r\nHost: docker\r\nConnection: close\r\n", method, path);
    if let Some(b) = body {
        req.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            b.len(),
            b
        ));
    } else {
        req.push_str("\r\n");
    }
    stream.write_all(req.as_bytes()).ok()?;
    let mut buf = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(_) => break, // read timeout: keep partial body (streams like /events stay open)
        }
    }
    let split = buf.iter().position(|&b| b == b'\n')?;
    let status_line = String::from_utf8_lossy(&buf[..split]);
    let status: u16 = status_line.split_whitespace().nth(1)?.parse().ok()?;
    let mut idx = split + 1;
    while idx + 3 < buf.len() {
        if &buf[idx..idx + 4] == b"\r\n\r\n" {
            break;
        }
        idx += 1;
    }
    let mut body_bytes = buf[idx + 4..].to_vec();
    let header_text = String::from_utf8_lossy(&buf[split + 1..idx.min(buf.len())]).to_lowercase();
    if header_text.contains("transfer-encoding: chunked") {
        let mut out = Vec::new();
        let mut pos = 0usize;
        while pos + 8 <= body_bytes.len() {
            let Some(nl) = body_bytes[pos..].iter().position(|&b| b == b'\n') else { break };
            let size_str_owned = String::from_utf8_lossy(&body_bytes[pos..pos + nl]).into_owned();
            let size = usize::from_str_radix(size_str_owned.trim().trim_start_matches('\r'), 16).ok()?;
            pos += nl + 1;
            if size == 0 {
                break;
            }
            out.extend_from_slice(&body_bytes[pos..(pos + size).min(body_bytes.len())]);
            pos += size + 2;
        }
        body_bytes = out;
    }
    Some((status, body_bytes))
}

fn http_request(method: &str, path: &str, body: Option<&str>) -> Option<(u16, Vec<u8>)> {
    http_request_timeout(method, path, body, 30)
}

fn get_json(path: &str) -> Option<Value> {
    let (status, body) = http_request("GET", path, None)?;
    if status != 200 {
        return None;
    }
    serde_json::from_slice(&body).ok()
}

fn parse_num(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(0.0),
        Value::String(s) => s.parse().unwrap_or(0.0),
        _ => 0.0,
    }
}

fn str_vec(v: Option<&Value>) -> Vec<String> {
    v.and_then(|x| x.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_default()
}

fn labels_map(v: Option<&Value>) -> std::collections::HashMap<String, String> {
    v.and_then(|x| x.as_object())
        .map(|o| o.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string()))).collect())
        .unwrap_or_default()
}

fn valid_id(id: &str) -> bool {
    id.len() >= 12 && id.chars().all(|c| c.is_ascii_hexdigit())
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 128 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_num_handles_number_and_string() {
        assert_eq!(parse_num(&serde_json::json!(42)), 42.0);
        assert_eq!(parse_num(&serde_json::json!("3.5")), 3.5);
        assert_eq!(parse_num(&serde_json::json!("bad")), 0.0);
        assert_eq!(parse_num(&Value::Null), 0.0);
    }

    #[test]
    fn valid_id_rejects_short_and_non_hex() {
        assert!(valid_id("0123456789abcdef"));
        assert!(!valid_id("abc"));
        assert!(!valid_id("zzzzzzzzzzzz"));
    }

    #[test]
    fn valid_name_rejects_slashes_and_empty() {
        assert!(valid_name("my-app_1"));
        assert!(!valid_name(""));
        assert!(!valid_name("a/b"));
    }

    #[test]
    fn validate_stack_yaml_accepts_valid() {
        let r = DockerClient::validate_stack_yaml("services:\n  web:\n    image: nginx:latest\n    ports:\n      - '8080:80'\n    environment:\n      - KEY=val\n");
        assert!(r.ok, "{:?}", r.errors);
        assert_eq!(r.services, vec!["web".to_string()]);
    }

    #[test]
    fn validate_stack_yaml_rejects_bad_yaml_and_missing_image() {
        assert!(!DockerClient::validate_stack_yaml("services: [").ok);
        let r = DockerClient::validate_stack_yaml("services:\n  web:\n    ports:\n      - '8080:80'\n");
        assert!(!r.ok);
        assert!(r.errors.iter().any(|e| e.contains("no image")));
    }

    #[test]
    fn validate_stack_yaml_rejects_bad_port_and_volume() {
        let r = DockerClient::validate_stack_yaml("services:\n  web:\n    image: nginx\n    ports:\n      - '99999:80'\n    volumes:\n      - bad\n");
        assert!(!r.ok);
        assert!(r.errors.iter().any(|e| e.contains("invalid port")));
        assert!(r.errors.iter().any(|e| e.contains("invalid volume")));
    }

    #[test]
    fn validate_stack_yaml_rejects_no_services() {
        assert!(!DockerClient::validate_stack_yaml("version: '3'\n").ok);
    }
}

pub struct DockerClient {
    gpu_candidates: std::sync::Mutex<(Vec<String>, f64)>,
}

impl DockerClient {
    pub fn new() -> Self {
        Self { gpu_candidates: std::sync::Mutex::new((Vec::new(), 0.0)) }
    }

    pub fn info(&self) -> DockerInfo {
        let Some(v) = get_json("/version") else {
            return DockerInfo {
                error: Some("cannot connect to /var/run/docker.sock".into()),
                ..Default::default()
            };
        };
        let mut info = DockerInfo {
            server_version: v.get("Version").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            api_version: v.get("ApiVersion").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            ..Default::default()
        };
        if let Some(sys) = get_json("/info") {
            info.ncpu = parse_num(sys.get("NCPU").unwrap_or(&Value::Null)) as u64;
            info.mem_total = parse_num(sys.get("MemTotal").unwrap_or(&Value::Null)) as u64;
            info.containers_running = parse_num(sys.get("ContainersRunning").unwrap_or(&Value::Null)) as u64;
            info.containers_total = parse_num(sys.get("Containers").unwrap_or(&Value::Null)) as u64;
            info.images = parse_num(sys.get("Images").unwrap_or(&Value::Null)) as u64;
        }
        info
    }

    pub fn containers(&self) -> Vec<ContainerInfo> {
        let Some(list) = get_json("/containers/json?all=1") else { return Vec::new() };
        let arr = match list.as_array() {
            Some(a) => a.clone(),
            None => return Vec::new(),
        };
        let running: Vec<String> = arr.iter()
            .filter(|c| c.get("State").and_then(|x| x.as_str()) == Some("running"))
            .filter_map(|c| c.get("Id").and_then(|x| x.as_str()).map(|id| id.chars().take(12).collect::<String>()))
            .collect();
        let handles: Vec<std::thread::JoinHandle<(String, (f64, u64, u64, u64, u64, u64, u64, u64))>> =
            running.iter().map(|id| {
                let id = id.clone();
                std::thread::spawn(move || (id.clone(), Self::stats_static(&id)))
            }).collect();
        let mut stats_map: std::collections::HashMap<String, (f64, u64, u64, u64, u64, u64, u64, u64)> = std::collections::HashMap::new();
        for h in handles {
            if let Ok((id, s)) = h.join() {
                stats_map.insert(id, s);
            }
        }
        let mut out = Vec::new();
        for c in &arr {
            let id = c.get("Id").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let short = id.chars().take(12).collect::<String>();
            let name = c
                .get("Names")
                .and_then(|x| x.as_array())
                .and_then(|a| a.first())
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .trim_start_matches('/')
                .to_string();
            let image = c.get("Image").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let state = c.get("State").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let status = c.get("Status").and_then(|x| x.as_str()).unwrap_or("").to_string();
            let created = parse_num(c.get("Created").unwrap_or(&Value::Null)) as i64;
            let ports: Vec<String> = c
                .get("Ports")
                .and_then(|x| x.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|p| {
                            let ip = p.get("IP").and_then(|x| x.as_str()).unwrap_or("");
                            let privp = p.get("PrivatePort").and_then(|x| x.as_u64()).unwrap_or(0);
                            let pubp = p.get("PublicPort").and_then(|x| x.as_u64());
                            let ty = p.get("Type").and_then(|x| x.as_str()).unwrap_or("tcp");
                            match pubp {
                                Some(pp) => Some(format!("{}:{}->{} ({})", ip, pp, privp, ty)),
                                None => Some(format!("{} ({} exposed)", privp, ty)),
                            }
                        })
                        .collect()
                })
                .unwrap_or_default();
            let (cpu_pct, mem_bytes, mem_limit, net_rx, net_tx, block_read, block_write, pids) =
                if state == "running" {
                    stats_map.get(&short).copied().unwrap_or((0.0, 0, 0, 0, 0, 0, 0, 0))
                } else {
                    (0.0, 0, 0, 0, 0, 0, 0, 0)
                };
            let mem_pct = if mem_limit > 0 {
                mem_bytes as f64 / mem_limit as f64 * 100.0
            } else {
                0.0
            };
            out.push(ContainerInfo {
                id: short,
                name,
                image,
                state,
                status,
                created,
                ports,
                cpu_pct,
                mem_bytes,
                mem_limit,
                mem_pct,
                net_rx,
                net_tx,
                block_read,
                block_write,
                pids,
                labels: labels_map(c.get("Labels")),
            });
        }
        out
    }

    fn stats_static(id: &str) -> (f64, u64, u64, u64, u64, u64, u64, u64) {
        let Some(v) = get_json(&format!("/containers/{}/stats?stream=0", id)) else {
            return (0.0, 0, 0, 0, 0, 0, 0, 0);
        };
        let cpu = v.get("cpu_stats").cloned().unwrap_or(Value::Null);
        let prev_cpu = v.get("precpu_stats").cloned().unwrap_or(Value::Null);
        let cpu_total = parse_num(cpu.get("cpu_usage").and_then(|x| x.get("total_usage")).unwrap_or(&Value::Null));
        let prev_total = parse_num(prev_cpu.get("cpu_usage").and_then(|x| x.get("total_usage")).unwrap_or(&Value::Null));
        let online = parse_num(cpu.get("online_cpus").unwrap_or(&Value::Null));
        let online = if online > 0.0 { online } else { 1.0 };
        let cpu_pct = if cpu_total > prev_total {
            (cpu_total - prev_total) / 1e9 * online * 100.0
        } else {
            0.0
        };
        let mem = v.get("memory_stats").cloned().unwrap_or(Value::Null);
        let mem_bytes = parse_num(mem.get("usage").unwrap_or(&Value::Null)) as u64;
        let mem_limit = parse_num(mem.get("limit").unwrap_or(&Value::Null)) as u64;
        let mut net_rx = 0u64;
        let mut net_tx = 0u64;
        if let Some(nets) = v.get("networks").and_then(|x| x.as_object()) {
            for (_, n) in nets {
                net_rx += parse_num(n.get("rx_bytes").unwrap_or(&Value::Null)) as u64;
                net_tx += parse_num(n.get("tx_bytes").unwrap_or(&Value::Null)) as u64;
            }
        }
        let mut block_read = 0u64;
        let mut block_write = 0u64;
        if let Some(io) = v
            .get("blkio_stats")
            .and_then(|x| x.get("io_service_bytes_recursive"))
            .and_then(|x| x.as_array())
        {
            for e in io {
                let op = e.get("op").and_then(|x| x.as_str()).unwrap_or("");
                let b = parse_num(e.get("value").unwrap_or(&Value::Null)) as u64;
                match op {
                    "Read" => block_read += b,
                    "Write" => block_write += b,
                    _ => {}
                }
            }
        }
        let pids = parse_num(v.get("pids_stats").and_then(|x| x.get("current")).unwrap_or(&Value::Null)) as u64;
        (cpu_pct, mem_bytes, mem_limit, net_rx, net_tx, block_read, block_write, pids)
    }

    pub fn gpu(&self) -> Option<GpuInfo> {
        let (cached, cached_at) = self.gpu_candidates.lock().unwrap().clone();
        let mut candidates = cached;
        if candidates.is_empty() || crate::collector::now() - cached_at > 60.0 {
            candidates.clear();
            if let Some(list) = get_json("/containers/json?all=1") {
                if let Some(arr) = list.as_array() {
                    for c in arr {
                        let Some(id) = c.get("Id").and_then(|x| x.as_str()) else { continue };
                        let short = id.chars().take(12).collect::<String>();
                        let Some(inspect) = get_json(&format!("/containers/{}/json", short)) else { continue };
                        let has_gpu = inspect
                            .get("HostConfig")
                            .and_then(|h| h.get("DeviceRequests"))
                            .and_then(|d| d.as_array())
                            .map(|a| !a.is_empty())
                            .unwrap_or(false);
                        if has_gpu {
                            candidates.push(short);
                        }
                    }
                }
            }
            *self.gpu_candidates.lock().unwrap() = (candidates.clone(), crate::collector::now());
        }
        if candidates.is_empty() {
            return None;
        }
        let query = "name,temperature.gpu,utilization.gpu,memory.used,memory.total,power.draw,power.limit,clocks.sm,clocks.mem,fan.speed";
        let body = serde_json::json!({
            "AttachStdout": true,
            "AttachStderr": true,
            "Tty": false,
            "Cmd": ["nvidia-smi", &format!("--query-gpu={}", query), "--format=csv,noheader,nounits"]
        })
        .to_string();
        for cid in &candidates {
            let Some((status, resp)) = http_request("POST", &format!("/containers/{}/exec", cid), Some(&body)) else { continue };
            if status != 201 {
                continue;
            }
            let Some(exec_id) = serde_json::from_slice::<Value>(&resp).ok().and_then(|v| v.get("Id").and_then(|x| x.as_str()).map(|s| s.to_string())) else { continue };
            let start_body = serde_json::json!({"Detach": false, "Tty": false}).to_string();
            let Some((status, out)) = http_request("POST", &format!("/exec/{}/start", &exec_id), Some(&start_body)) else { continue };
            if status != 200 {
                continue;
            }
            let mut text = String::new();
            let mut pos = 0usize;
            while pos + 8 <= out.len() {
                let size = u32::from_be_bytes([out[pos + 4], out[pos + 5], out[pos + 6], out[pos + 7]]) as usize;
                pos += 8;
                if pos + size > out.len() {
                    break;
                }
                text.push_str(&String::from_utf8_lossy(&out[pos..pos + size]));
                pos += size;
            }
            let Some(line) = text.lines().next() else { continue };
            let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
            if parts.len() < 10 {
                continue;
            }
            return Some(GpuInfo {
                name: parts[0].to_string(),
                temp_c: parts.get(1).and_then(|s| s.parse::<f64>().ok()),
                util_pct: parts.get(2).and_then(|s| s.parse::<f64>().ok()),
                mem_used_mib: parts.get(3).and_then(|s| s.parse::<f64>().ok()),
                mem_total_mib: parts.get(4).and_then(|s| s.parse::<f64>().ok()),
                power_w: parts.get(5).and_then(|s| s.parse::<f64>().ok()),
                power_limit_w: parts.get(6).and_then(|s| s.parse::<f64>().ok()),
                clock_sm_mhz: parts.get(7).and_then(|s| s.parse::<f64>().ok()),
                clock_mem_mhz: parts.get(8).and_then(|s| s.parse::<f64>().ok()),
                fan_pct: parts.get(9).and_then(|s| s.parse::<f64>().ok()),
                source: format!("nvidia-smi via container {}", cid),
                ts: crate::collector::now(),
            });
        }
        None
    }

    // --- Management ---

    pub fn container_action(&self, id: &str, action: &str) -> Result<(), String> {
        if !valid_id(id) {
            return Err("invalid container id".into());
        }
        let (method, endpoint) = match action {
            "start" => ("POST", format!("/containers/{}/start", id)),
            "stop" => ("POST", format!("/containers/{}/stop?t=10", id)),
            "restart" => ("POST", format!("/containers/{}/restart?t=10", id)),
            "kill" => ("POST", format!("/containers/{}/kill", id)),
            "pause" => ("POST", format!("/containers/{}/pause", id)),
            "unpause" => ("POST", format!("/containers/{}/unpause", id)),
            "remove" => ("DELETE", format!("/containers/{}?force=1", id)),
            _ => return Err("unknown action".into()),
        };
        let Some((status, _)) = http_request(method, &endpoint, Some("")) else {
            return Err("docker socket unavailable".into());
        };
        if status == 204 || status == 200 || status == 304 {
            Ok(())
        } else {
            Err(format!("docker rejected action (HTTP {})", status))
        }
    }

    pub fn inspect_container(&self, id: &str) -> Option<ContainerDetail> {
        if !valid_id(id) {
            return None;
        }
        let v = get_json(&format!("/containers/{}/json", id))?;
        let cfg = v.get("Config").cloned().unwrap_or(Value::Null);
        let host = v.get("HostConfig").cloned().unwrap_or(Value::Null);
        let state = v.get("State").cloned().unwrap_or(Value::Null);
        let networks: Vec<String> = v
            .get("NetworkSettings")
            .and_then(|n| n.get("Networks"))
            .and_then(|n| n.as_object())
            .map(|o| o.keys().cloned().collect())
            .unwrap_or_default();
        let volumes: Vec<String> = host
            .get("Binds")
            .and_then(|b| b.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();
        let ports: Vec<String> = host
            .get("PortBindings")
            .and_then(|p| p.as_object())
            .map(|o| o.iter().filter_map(|(k, v)| {
                v.as_array().and_then(|a| a.first()).and_then(|x| x.get("HostPort")).and_then(|hp| hp.as_str()).map(|hp| format!("{}->{}", k.trim_end_matches("/tcp"), hp))
            }).collect())
            .unwrap_or_default();
        Some(ContainerDetail {
            id: v.get("Id").and_then(|x| x.as_str()).unwrap_or(id).to_string(),
            name: v.get("Name").and_then(|x| x.as_str()).unwrap_or("").trim_start_matches('/').to_string(),
            image: cfg.get("Image").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            state: state.get("Status").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            status: state.get("Status").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            created: parse_num(v.get("Created").unwrap_or(&Value::Null)) as i64,
            ports,
            labels: labels_map(cfg.get("Labels")),
            env: str_vec(cfg.get("Env")),
            cmd: str_vec(cfg.get("Cmd")),
            entrypoint: str_vec(cfg.get("Entrypoint")),
            networks,
            volumes,
            restart_policy: host.get("RestartPolicy").and_then(|r| r.get("Name")).and_then(|x| x.as_str()).unwrap_or("no").to_string(),
            raw: v,
        })
    }

    pub fn container_logs(&self, id: &str, tail: u32) -> Option<String> {
        if !valid_id(id) {
            return None;
        }
        let tail = tail.clamp(1, 500);
        let Some((status, body)) = http_request("GET", &format!("/containers/{}/logs?tail={}&timestamps=1&stdout=1&stderr=1", id, tail), None) else {
            return None;
        };
        if status != 200 {
            return None;
        }
        Some(String::from_utf8_lossy(&body).to_string())
    }

    pub fn exec(&self, id: &str, req: &ExecReq) -> Result<String, String> {
        if !valid_id(id) || req.cmd.is_empty() {
            return Err("invalid container id or empty command".into());
        }
        let body = serde_json::json!({
            "AttachStdout": true,
            "AttachStderr": true,
            "AttachStdin": req.stdin.is_some(),
            "Tty": req.tty.unwrap_or(false),
            "Cmd": req.cmd,
        })
        .to_string();
        let Some((status, resp)) = http_request("POST", &format!("/containers/{}/exec", id), Some(&body)) else {
            return Err("docker socket unavailable".into());
        };
        if status != 201 {
            return Err(format!("exec create failed (HTTP {})", status));
        }
        let Some(exec_id) = serde_json::from_slice::<Value>(&resp).ok().and_then(|v| v.get("Id").and_then(|x| x.as_str()).map(|s| s.to_string())) else {
            return Err("no exec id".into());
        };
        let start_body = serde_json::json!({"Detach": false, "Tty": req.tty.unwrap_or(false)}).to_string();
        let Some((status, out)) = http_request("POST", &format!("/exec/{}/start", &exec_id), Some(&start_body)) else {
            return Err("docker socket unavailable".into());
        };
        if status != 200 {
            return Err(format!("exec start failed (HTTP {})", status));
        }
        if req.tty.unwrap_or(false) {
            return Ok(String::from_utf8_lossy(&out).to_string());
        }
        // Docker multiplexes stdout/stderr as 8-byte header + payload frames.
        let mut text = String::new();
        let mut pos = 0usize;
        while pos + 8 <= out.len() {
            let size = u32::from_be_bytes([out[pos + 4], out[pos + 5], out[pos + 6], out[pos + 7]]) as usize;
            pos += 8;
            if pos + size > out.len() {
                break;
            }
            text.push_str(&String::from_utf8_lossy(&out[pos..pos + size]));
            pos += size;
        }
        Ok(text)
    }

    pub fn create_container(&self, req: &CreateContainerReq) -> Result<String, String> {
        if req.image.is_empty() || req.image.len() > 512 {
            return Err("invalid image".into());
        }
        let mut labels = serde_json::json!({"dora.managed": "true"});
        if let Some(name) = &req.name {
            if name.contains('-') {
                if let Some((stack, _svc)) = name.split_once('-') {
                    if valid_name(stack) {
                        labels["com.docker.compose.project"] = serde_json::json!(stack);
                    }
                }
            }
        }
        let mut body = serde_json::json!({
            "Image": req.image,
            "Labels": labels,
        });
        if let Some(name) = &req.name {
            if !valid_name(name) {
                return Err("invalid name".into());
            }
        }
        if let Some(cmd) = &req.command {
            if !cmd.is_empty() {
                body["Cmd"] = serde_json::json!(cmd);
            }
        }
        if let Some(env) = &req.env {
            body["Env"] = serde_json::json!(env);
        }
        if let Some(ports) = &req.ports {
            let mut host_config = serde_json::json!({});
            let mut bindings = serde_json::json!({});
            let mut exposed = serde_json::json!({});
            for p in ports {
                let Some((host, container)) = p.split_once(':') else { continue };
                let Ok(h) = host.parse::<u64>() else { continue };
                let Ok(c) = container.parse::<u64>() else { continue };
                if h == 0 || c == 0 || h > 65535 || c > 65535 {
                    continue;
                }
                let key = format!("{}/tcp", c);
                bindings[key.clone()] = serde_json::json!([{"HostPort": format!("{}", h)}]);
                exposed[key] = serde_json::json!({});
            }
            host_config["PortBindings"] = bindings;
            body["HostConfig"] = host_config;
            body["ExposedPorts"] = exposed;
        }
        if let Some(vols) = &req.volumes {
            body["HostConfig"]["Binds"] = serde_json::json!(vols);
        }
        if let Some(net) = &req.network {
            if !valid_name(net) {
                return Err("invalid network".into());
            }
            body["HostConfig"]["NetworkMode"] = serde_json::json!(net);
        }
        if let Some(policy) = &req.restart_policy {
            if !["no", "always", "unless-stopped", "on-failure"].contains(&policy.as_str()) {
                return Err("invalid restart policy".into());
            }
            body["HostConfig"]["RestartPolicy"] = serde_json::json!({"Name": policy});
        }
        let create_url = match &req.name {
            Some(name) => format!("/containers/create?name={}", name),
            None => "/containers/create".to_string(),
        };
        let Some((status, resp)) = http_request("POST", &create_url, Some(&body.to_string())) else {
            return Err("docker socket unavailable".into());
        };
        if status != 201 {
            return Err(format!("create failed (HTTP {})", status));
        }
        serde_json::from_slice::<Value>(&resp)
            .ok()
            .and_then(|v| v.get("Id").and_then(|x| x.as_str()).map(|s| s.to_string()))
            .ok_or_else(|| "no container id".into())
    }

    pub fn pull_image(&self, image: &str) -> Result<(), String> {
        if image.is_empty() || image.len() > 512 || image.contains(' ') {
            return Err("invalid image name".into());
        }
        let encoded = image.replace('/', "%2F");
        let Some((status, _)) = http_request("POST", &format!("/images/create?fromImage={}", encoded), None) else {
            return Err("docker socket unavailable".into());
        };
        if status == 200 {
            Ok(())
        } else {
            Err(format!("pull failed (HTTP {})", status))
        }
    }

    pub fn build_image(&self, req: &BuildImageReq) -> Result<(), String> {
        if req.dockerfile.is_empty() || req.dockerfile.len() > 65536 {
            return Err("invalid dockerfile".into());
        }
        let mut tar = Vec::new();
        let mut add_file = |name: &str, data: &[u8]| {
            let mut header = [0u8; 512];
            let nlen = name.len().min(100);
            header[..nlen].copy_from_slice(&name.as_bytes()[..nlen]);
            header[100..108].copy_from_slice(b"0000644\0");
            header[108..116].copy_from_slice(b"0000000\0");
            header[116..124].copy_from_slice(b"0000000\0");
            let size = format!("{:0>11o}\0", data.len());
            header[124..136].copy_from_slice(size.as_bytes());
            header[136..148].copy_from_slice(b"00000000000\0");
            header[148..156].copy_from_slice(b"        ");
            header[156] = b'0';
            let mut checksum: u32 = 0;
            for b in header.iter() { checksum += *b as u32; }
            let cs = format!("{:0>6o}\0 ", checksum);
            header[148..156].copy_from_slice(cs.as_bytes());
            tar.extend_from_slice(&header);
            tar.extend_from_slice(data);
            let pad = (512 - (data.len() % 512)) % 512;
            tar.extend_from_slice(&vec![0u8; pad]);
        };
        add_file("Dockerfile", req.dockerfile.as_bytes());
        if let Some(files) = &req.files {
            for (name, content) in files {
                if name.is_empty() || name.len() > 100 || name.contains("..") || name.starts_with('/') {
                    return Err("invalid context file name".into());
                }
                add_file(name, content.as_bytes());
            }
        }
        tar.extend_from_slice(&[0u8; 1024]);
        let mut path = "/build?dockerfile=Dockerfile".to_string();
        if let Some(tag) = &req.tag {
            if !tag.is_empty() && tag.len() <= 512 && !tag.contains(' ') {
                path.push_str(&format!("&t={}", tag.replace('/', "%2F")));
            }
        }
        if let Some(args) = &req.args {
            for (k, v) in args {
                if !k.is_empty() && k.len() <= 128 && !k.contains(' ') {
                    path.push_str(&format!("&buildarg[{}]={}", k, v.replace(' ', "%20")));
                }
            }
        }
        let mut stream = UnixStream::connect(SOCKET).map_err(|_| "docker socket unavailable".to_string())?;
        stream.set_read_timeout(Some(Duration::from_secs(120))).ok();
        stream.set_write_timeout(Some(Duration::from_secs(120))).ok();
        let req_head = format!(
            "POST {} HTTP/1.1\r\nHost: docker\r\nContent-Type: application/x-tar\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            path, tar.len()
        );
        stream.write_all(req_head.as_bytes()).map_err(|_| "write failed".to_string())?;
        stream.write_all(&tar).map_err(|_| "write failed".to_string())?;
        let mut buf = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
                Err(_) => break,
            }
        }
        let status_line = String::from_utf8_lossy(&buf).into_owned();
        let status: u16 = status_line.lines().next().and_then(|l| l.split_whitespace().nth(1)).and_then(|s| s.parse().ok()).unwrap_or(0);
        if status == 200 {
            Ok(())
        } else {
            Err(format!("build failed (HTTP {})", status))
        }
    }

    pub fn images(&self) -> Vec<ImageInfo> {
        let Some(list) = get_json("/images/json") else { return Vec::new() };
        let Some(arr) = list.as_array() else { return Vec::new() };
        arr.iter().map(|i| ImageInfo {
            id: i.get("Id").and_then(|x| x.as_str()).unwrap_or("").chars().take(12).collect(),
            repo_tags: str_vec(i.get("RepoTags")),
            repo_digests: str_vec(i.get("RepoDigests")),
            size: parse_num(i.get("Size").unwrap_or(&Value::Null)) as u64,
            created: parse_num(i.get("Created").unwrap_or(&Value::Null)) as i64,
            labels: labels_map(i.get("Labels")),
        }).collect()
    }

    pub fn rename_container(&self, id: &str, req: &RenameContainerReq) -> Result<(), String> {
        if !valid_id(id) {
            return Err("invalid container id".into());
        }
        if !valid_name(&req.name) {
            return Err("invalid name".into());
        }
        let encoded = req.name.replace('/', "%2F");
        let Some((status, _)) = http_request("POST", &format!("/containers/{}/rename?name={}", id, encoded), None) else {
            return Err("docker socket unavailable".into());
        };
        if status == 204 {
            Ok(())
        } else {
            Err(format!("rename failed (HTTP {})", status))
        }
    }

    pub fn inspect_image(&self, id: &str) -> Option<ImageDetail> {
        if id.is_empty() || id.len() > 512 || id.contains(' ') || id.contains('\n') {
            return None;
        }
        let encoded = id.replace('/', "%2F");
        let v = get_json(&format!("/images/{}/json", encoded))?;
        let cfg = v.get("Config").cloned().unwrap_or(Value::Null);
        let exposed: Vec<String> = cfg
            .get("ExposedPorts")
            .and_then(|x| x.as_object())
            .map(|o| o.keys().cloned().collect())
            .unwrap_or_default();
        Some(ImageDetail {
            id: v.get("Id").and_then(|x| x.as_str()).unwrap_or(id).to_string(),
            repo_tags: str_vec(v.get("RepoTags")),
            repo_digests: str_vec(v.get("RepoDigests")),
            size: parse_num(v.get("Size").unwrap_or(&Value::Null)) as u64,
            created: parse_num(v.get("Created").unwrap_or(&Value::Null)) as i64,
            architecture: v.get("Architecture").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            os: v.get("Os").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            author: cfg.get("Author").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            comment: cfg.get("Comment").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            env: str_vec(cfg.get("Env")),
            cmd: str_vec(cfg.get("Cmd")),
            entrypoint: str_vec(cfg.get("Entrypoint")),
            working_dir: cfg.get("WorkingDir").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            exposed_ports: exposed,
            labels: labels_map(cfg.get("Labels")),
            raw: v,
        })
    }

    pub fn prune_images(&self) -> Result<(), String> {
        let Some((status, _)) = http_request("POST", "/images/prune?all=1", None) else {
            return Err("docker socket unavailable".into());
        };
        if status == 200 || status == 204 {
            Ok(())
        } else {
            Err(format!("prune images failed (HTTP {})", status))
        }
    }

    pub fn prune_volumes(&self) -> Result<(), String> {
        let Some((status, _)) = http_request("POST", "/volumes/prune", None) else {
            return Err("docker socket unavailable".into());
        };
        if status == 200 || status == 204 {
            Ok(())
        } else {
            Err(format!("prune volumes failed (HTTP {})", status))
        }
    }

    pub fn prune_networks(&self) -> Result<(), String> {
        let Some((status, _)) = http_request("POST", "/networks/prune", None) else {
            return Err("docker socket unavailable".into());
        };
        if status == 200 || status == 204 {
            Ok(())
        } else {
            Err(format!("prune networks failed (HTTP {})", status))
        }
    }

    pub fn image_action(&self, id: &str, action: &str) -> Result<(), String> {
        if action == "prune" {
            return self.prune_images();
        }
        if !valid_id(id) {
            return Err("invalid image id".into());
        }
        let endpoint = match action {
            "remove" => format!("/images/{}?force=1", id),
            _ => return Err("unknown action".into()),
        };
        let Some((status, _)) = http_request("DELETE", &endpoint, None) else {
            return Err("docker socket unavailable".into());
        };
        if status == 200 || status == 204 {
            Ok(())
        } else {
            Err(format!("docker rejected action (HTTP {})", status))
        }
    }

    pub fn create_image(&self, req: &CreateImageReq) -> Result<(), String> {
        if req.from_image.is_empty() {
            return Err("from_image required".into());
        }
        let mut body = serde_json::json!({"fromImage": req.from_image});
        if let Some(repo) = &req.repo {
            body["repo"] = serde_json::json!(repo);
        }
        if let Some(tag) = &req.tag {
            body["tag"] = serde_json::json!(tag);
        }
        let Some((status, _)) = http_request("POST", "/images/create", Some(&body.to_string())) else {
            return Err("docker socket unavailable".into());
        };
        if status == 200 {
            Ok(())
        } else {
            Err(format!("create image failed (HTTP {})", status))
        }
    }

    pub fn volumes(&self) -> Vec<VolumeInfo> {
        let Some(list) = get_json("/volumes") else { return Vec::new() };
        let Some(arr) = list.get("Volumes").and_then(|x| x.as_array()) else { return Vec::new() };
        arr.iter().map(|v| VolumeInfo {
            name: v.get("Name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            driver: v.get("Driver").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            created_at: v.get("CreatedAt").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            mountpoint: v.get("Mountpoint").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            labels: labels_map(v.get("Labels")),
        }).collect()
    }

    pub fn create_volume(&self, req: &CreateVolumeReq) -> Result<(), String> {
        if !valid_name(&req.name) {
            return Err("invalid volume name".into());
        }
        let mut body = serde_json::json!({"Name": req.name});
        if let Some(d) = &req.driver {
            body["Driver"] = serde_json::json!(d);
        }
        if let Some(l) = &req.labels {
            body["Labels"] = serde_json::json!(l);
        }
        let Some((status, _)) = http_request("POST", "/volumes/create", Some(&body.to_string())) else {
            return Err("docker socket unavailable".into());
        };
        if status == 201 {
            Ok(())
        } else {
            Err(format!("create volume failed (HTTP {})", status))
        }
    }

    pub fn remove_volume(&self, name: &str) -> Result<(), String> {
        if !valid_name(name) {
            return Err("invalid volume name".into());
        }
        let Some((status, _)) = http_request("DELETE", &format!("/volumes/{}", name), None) else {
            return Err("docker socket unavailable".into());
        };
        if status == 204 {
            Ok(())
        } else {
            Err(format!("remove volume failed (HTTP {})", status))
        }
    }

    pub fn networks(&self) -> Vec<NetworkInfo> {
        let Some(list) = get_json("/networks") else { return Vec::new() };
        let Some(arr) = list.as_array() else { return Vec::new() };
        arr.iter().map(|n| NetworkInfo {
            id: n.get("Id").and_then(|x| x.as_str()).unwrap_or("").chars().take(12).collect(),
            name: n.get("Name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            driver: n.get("Driver").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            scope: n.get("Scope").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            internal: n.get("Internal").and_then(|x| x.as_bool()).unwrap_or(false),
            attachable: n.get("Attachable").and_then(|x| x.as_bool()).unwrap_or(false),
            containers: n.get("Containers").and_then(|x| x.as_object()).map(|o| o.len() as u64).unwrap_or(0),
            labels: labels_map(n.get("Labels")),
        }).collect()
    }

    pub fn create_network(&self, req: &CreateNetworkReq) -> Result<(), String> {
        if !valid_name(&req.name) {
            return Err("invalid network name".into());
        }
        let mut body = serde_json::json!({"Name": req.name});
        if let Some(d) = &req.driver {
            body["Driver"] = serde_json::json!(d);
        }
        if let Some(i) = req.internal {
            body["Internal"] = serde_json::json!(i);
        }
        if let Some(a) = req.attachable {
            body["Attachable"] = serde_json::json!(a);
        }
        if let Some(l) = &req.labels {
            body["Labels"] = serde_json::json!(l);
        }
        let Some((status, _)) = http_request("POST", "/networks/create", Some(&body.to_string())) else {
            return Err("docker socket unavailable".into());
        };
        if status == 201 {
            Ok(())
        } else {
            Err(format!("create network failed (HTTP {})", status))
        }
    }

    pub fn remove_network(&self, id: &str) -> Result<(), String> {
        if !valid_id(id) {
            return Err("invalid network id".into());
        }
        let Some((status, _)) = http_request("DELETE", &format!("/networks/{}", id), None) else {
            return Err("docker socket unavailable".into());
        };
        if status == 204 {
            Ok(())
        } else {
            Err(format!("remove network failed (HTTP {})", status))
        }
    }

    pub fn container_top(&self, id: &str) -> Option<Vec<ProcessRow>> {
        if !valid_id(id) {
            return None;
        }
        let Some((status, body)) = http_request_timeout("GET", &format!("/containers/{}/top", id), None, 5) else { return None };
        if status != 200 {
            return None;
        }
        let v: Value = serde_json::from_slice(&body).ok()?;
        let Some(rows) = v.get("Processes").and_then(|x| x.as_array()) else { return None };
        let titles = v.get("Titles").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect::<Vec<_>>()).unwrap_or_default();
        let pid_idx = titles.iter().position(|t| t.to_lowercase().contains("pid")).unwrap_or(0);
        let cmd_idx = titles.iter().position(|t| t.to_lowercase().contains("command")).unwrap_or(1);
        Some(rows.iter().map(|r| {
            let arr = r.as_array().cloned().unwrap_or_default();
            ProcessRow {
                pid: arr.get(pid_idx).and_then(|x| x.as_str()).unwrap_or("").to_string(),
                command: arr.get(cmd_idx).and_then(|x| x.as_str()).unwrap_or("").to_string(),
            }
        }).collect())
    }

    pub fn container_stats(&self, id: &str) -> Option<Value> {
        if !valid_id(id) {
            return None;
        }
        let Some((status, body)) = http_request_timeout("GET", &format!("/containers/{}/stats?stream=0", id), None, 5) else { return None };
        if status != 200 {
            return None;
        }
        serde_json::from_slice(&body).ok()
    }

    pub fn update_container(&self, id: &str, req: &UpdateContainerReq) -> Result<(), String> {
        if !valid_id(id) {
            return Err("invalid container id".into());
        }
        let mut body = serde_json::json!({});
        if let Some(p) = &req.restart_policy {
            if !["no", "always", "unless-stopped", "on-failure"].contains(&p.as_str()) {
                return Err("invalid restart policy".into());
            }
            body["RestartPolicy"] = serde_json::json!({"Name": p});
        }
        if let Some(c) = req.cpu_shares {
            body["CpuShares"] = serde_json::json!(c);
        }
        if let Some(m) = req.memory {
            body["Memory"] = serde_json::json!(m);
        }
        if let Some(s) = req.memory_swap {
            body["MemorySwap"] = serde_json::json!(s);
        }
        if let Some(t) = req.stop_timeout {
            body["StopTimeout"] = serde_json::json!(t);
        }
        let Some((status, _)) = http_request("POST", &format!("/containers/{}/update", id), Some(&body.to_string())) else {
            return Err("docker socket unavailable".into());
        };
        if status == 200 || status == 204 {
            Ok(())
        } else {
            Err(format!("update failed (HTTP {})", status))
        }
    }

    pub fn duplicate_container(&self, id: &str, req: &DuplicateReq) -> Result<String, String> {
        if !valid_id(id) {
            return Err("invalid container id".into());
        }
        let Some(v) = get_json(&format!("/containers/{}/json", id)) else {
            return Err("container not found".into());
        };
        let cfg = v.get("Config").cloned().unwrap_or(Value::Null);
        let host = v.get("HostConfig").cloned().unwrap_or(Value::Null);
        let image = cfg.get("Image").and_then(|x| x.as_str()).unwrap_or("").to_string();
        if image.is_empty() {
            return Err("no image".into());
        }
        let mut body = serde_json::json!({
            "Image": image,
            "Labels": {"dora.managed": "true"},
        });
        if let Some(cmd) = cfg.get("Cmd").and_then(|x| x.as_array()) {
            body["Cmd"] = serde_json::json!(cmd);
        }
        if let Some(env) = cfg.get("Env").and_then(|x| x.as_array()) {
            body["Env"] = serde_json::json!(env);
        }
        if let Some(ep) = cfg.get("Entrypoint").and_then(|x| x.as_array()) {
            body["Entrypoint"] = serde_json::json!(ep);
        }
        if let Some(pb) = host.get("PortBindings").and_then(|x| x.as_object()) {
            body["HostConfig"]["PortBindings"] = serde_json::json!(pb);
        }
        if let Some(binds) = host.get("Binds").and_then(|x| x.as_array()) {
            body["HostConfig"]["Binds"] = serde_json::json!(binds);
        }
        if let Some(nm) = host.get("NetworkMode").and_then(|x| x.as_str()) {
            body["HostConfig"]["NetworkMode"] = serde_json::json!(nm);
        }
        if let Some(rp) = host.get("RestartPolicy").and_then(|x| x.as_object()) {
            body["HostConfig"]["RestartPolicy"] = serde_json::json!(rp);
        }
        let name = req.name.clone().unwrap_or_else(|| format!("{}-copy", v.get("Name").and_then(|x| x.as_str()).unwrap_or("container").trim_start_matches('/')));
        if !valid_name(&name) {
            return Err("invalid name".into());
        }
        body["name"] = serde_json::json!(name);
        let Some((status, resp)) = http_request("POST", "/containers/create", Some(&body.to_string())) else {
            return Err("docker socket unavailable".into());
        };
        if status != 201 {
            return Err(format!("duplicate failed (HTTP {})", status));
        }
        serde_json::from_slice::<Value>(&resp)
            .ok()
            .and_then(|v| v.get("Id").and_then(|x| x.as_str()).map(|s| s.to_string()))
            .ok_or_else(|| "no container id".into())
    }

    pub fn prune_containers(&self) -> Result<(), String> {
        let Some((status, _)) = http_request("POST", "/containers/prune", None) else {
            return Err("docker socket unavailable".into());
        };
        if status == 200 || status == 204 {
            Ok(())
        } else {
            Err(format!("prune containers failed (HTTP {})", status))
        }
    }

    pub fn image_history(&self, id: &str) -> Option<Vec<ImageHistoryEntry>> {
        if id.is_empty() || id.len() > 512 || id.contains(' ') || id.contains('\n') {
            return None;
        }
        let encoded = id.replace('/', "%2F");
        let Some(list) = get_json(&format!("/images/{}/history", encoded)) else { return None };
        let Some(arr) = list.as_array() else { return None };
        Some(arr.iter().map(|h| ImageHistoryEntry {
            id: h.get("Id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            created: parse_num(h.get("Created").unwrap_or(&Value::Null)) as i64,
            created_by: h.get("CreatedBy").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            size: parse_num(h.get("Size").unwrap_or(&Value::Null)) as u64,
            tags: h.get("Tags").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect()).unwrap_or_default(),
        }).collect())
    }

    pub fn push_image(&self, id: &str) -> Result<(), String> {
        if id.is_empty() || id.len() > 512 || id.contains(' ') || id.contains('\n') {
            return Err("invalid image".into());
        }
        let encoded = id.replace('/', "%2F");
        let Some((status, _)) = http_request("POST", &format!("/images/{}/push", encoded), None) else {
            return Err("docker socket unavailable".into());
        };
        if status == 200 {
            Ok(())
        } else {
            Err(format!("push failed (HTTP {})", status))
        }
    }

    pub fn tag_image(&self, id: &str, req: &TagReq) -> Result<(), String> {
        if id.is_empty() || id.len() > 512 || id.contains(' ') || id.contains('\n') {
            return Err("invalid image".into());
        }
        if req.repo.is_empty() || req.tag.is_empty() || req.repo.len() > 512 || req.tag.len() > 128 {
            return Err("invalid repo/tag".into());
        }
        let encoded = id.replace('/', "%2F");
        let Some((status, _)) = http_request("POST", &format!("/images/{}/tag?repo={}&tag={}", encoded, req.repo.replace('/', "%2F"), req.tag), None) else {
            return Err("docker socket unavailable".into());
        };
        if status == 201 || status == 200 {
            Ok(())
        } else {
            Err(format!("tag failed (HTTP {})", status))
        }
    }

    pub fn commit_container(&self, id: &str, req: &CommitReq) -> Result<String, String> {
        if !valid_id(id) {
            return Err("invalid container id".into());
        }
        let mut body = serde_json::json!({});
        if let Some(r) = &req.repo {
            body["repo"] = serde_json::json!(r);
        }
        if let Some(t) = &req.tag {
            body["tag"] = serde_json::json!(t);
        }
        if let Some(c) = &req.comment {
            body["comment"] = serde_json::json!(c);
        }
        if let Some(a) = &req.author {
            body["author"] = serde_json::json!(a);
        }
        let Some((status, resp)) = http_request("POST", &format!("/commit?container={}", id), Some(&body.to_string())) else {
            return Err("docker socket unavailable".into());
        };
        if status != 201 {
            return Err(format!("commit failed (HTTP {})", status));
        }
        serde_json::from_slice::<Value>(&resp)
            .ok()
            .and_then(|v| v.get("Id").and_then(|x| x.as_str()).map(|s| s.to_string()))
            .ok_or_else(|| "no image id".into())
    }

    pub fn inspect_volume(&self, name: &str) -> Option<VolumeDetail> {
        if !valid_name(name) {
            return None;
        }
        let v = get_json(&format!("/volumes/{}", name))?;
        Some(VolumeDetail {
            name: v.get("Name").and_then(|x| x.as_str()).unwrap_or(name).to_string(),
            driver: v.get("Driver").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            driver_opts: labels_map(v.get("DriverOpts")),
            created_at: v.get("CreatedAt").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            mountpoint: v.get("Mountpoint").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            usage: v.get("UsageData").and_then(|u| Some(VolumeUsage {
                size: parse_num(u.get("Size").unwrap_or(&Value::Null)) as u64,
                refcount: parse_num(u.get("RefCount").unwrap_or(&Value::Null)) as u64,
            })),
            labels: labels_map(v.get("Labels")),
            raw: v,
        })
    }

    pub fn inspect_network(&self, id: &str) -> Option<NetworkDetail> {
        if !valid_id(id) {
            return None;
        }
        let v = get_json(&format!("/networks/{}", id))?;
        let containers = v.get("Containers").and_then(|c| c.as_object()).map(|o| o.iter().map(|(k, val)| NetworkContainer {
            id: k.clone(),
            name: val.get("Name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            ipv4_address: val.get("IPv4Address").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            ipv6_address: val.get("IPv6Address").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        }).collect()).unwrap_or_default();
        Some(NetworkDetail {
            id: v.get("Id").and_then(|x| x.as_str()).unwrap_or(id).to_string(),
            name: v.get("Name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            driver: v.get("Driver").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            scope: v.get("Scope").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            internal: v.get("Internal").and_then(|x| x.as_bool()).unwrap_or(false),
            attachable: v.get("Attachable").and_then(|x| x.as_bool()).unwrap_or(false),
            ipam: v.get("IPAM").cloned().unwrap_or(Value::Null),
            containers,
            labels: labels_map(v.get("Labels")),
            raw: v,
        })
    }

    pub fn connect_network(&self, network: &str, req: &ConnectReq) -> Result<(), String> {
        if !valid_name(network) || !valid_id(&req.container) {
            return Err("invalid network or container id".into());
        }
        let mut body = serde_json::json!({"Container": req.container});
        if let Some(a) = &req.aliases {
            body["Aliases"] = serde_json::json!(a);
        }
        let Some((status, _)) = http_request("POST", &format!("/networks/{}/connect", network), Some(&body.to_string())) else {
            return Err("docker socket unavailable".into());
        };
        if status == 200 || status == 204 {
            Ok(())
        } else {
            Err(format!("connect failed (HTTP {})", status))
        }
    }

    pub fn disconnect_network(&self, network: &str, container: &str) -> Result<(), String> {
        if !valid_name(network) || !valid_id(container) {
            return Err("invalid network or container id".into());
        }
        let body = serde_json::json!({"Container": container, "Force": true}).to_string();
        let Some((status, _)) = http_request("POST", &format!("/networks/{}/disconnect", network), Some(&body)) else {
            return Err("docker socket unavailable".into());
        };
        if status == 200 || status == 204 {
            Ok(())
        } else {
            Err(format!("disconnect failed (HTTP {})", status))
        }
    }

    pub fn events(&self, since: Option<u64>) -> Vec<Value> {
        let path = match since {
            Some(s) => format!("/events?since={}", s),
            None => "/events?since=0".to_string(),
        };
        let Some((status, body)) = http_request_timeout("GET", &path, None, 2) else { return Vec::new() };
        if status != 200 {
            return Vec::new();
        }
        let mut out = Vec::new();
        for line in String::from_utf8_lossy(&body).lines() {
            if let Ok(v) = serde_json::from_str::<Value>(line) {
                out.push(v);
            }
        }
        out.into_iter().rev().take(100).collect()
    }

    pub fn disk_usage(&self) -> Option<DiskUsage> {
        let Some(v) = get_json("/system/df") else { return None };
        let entry = |usage_key: &str| -> UsageEntry {
            let usage = v.get(usage_key);
            UsageEntry {
                total: usage.and_then(|u| u.get("TotalCount")).map(|x| parse_num(x) as u64).unwrap_or(0),
                active: usage.and_then(|u| u.get("ActiveCount")).map(|x| parse_num(x) as u64).unwrap_or(0),
                size: usage.and_then(|u| u.get("TotalSize")).map(|x| parse_num(x) as u64).unwrap_or(0),
                reclaimable: usage.and_then(|u| u.get("Reclaimable")).and_then(|x| x.as_str()).unwrap_or("").to_string(),
            }
        };
        Some(DiskUsage {
            images: entry("ImageUsage"),
            containers: entry("ContainerUsage"),
            volumes: entry("VolumeUsage"),
            build_cache: entry("BuildCacheUsage"),
        })
    }

    pub fn prune_system(&self) -> Result<(), String> {
        let Some((status, _)) = http_request("POST", "/system/prune", None) else {
            return Err("docker socket unavailable".into());
        };
        if status == 200 || status == 204 {
            Ok(())
        } else {
            Err(format!("system prune failed (HTTP {})", status))
        }
    }

    pub fn search_registry(&self, query: &str) -> Vec<RegistrySearchResult> {
        if query.is_empty() || query.len() > 128 || query.contains(' ') || query.contains('\n') {
            return Vec::new();
        }
        let Some(list) = get_json(&format!("/registry/search?query={}", query.replace('/', "%2F"))) else { return Vec::new() };
        let Some(arr) = list.as_array() else { return Vec::new() };
        arr.iter().map(|r| RegistrySearchResult {
            name: r.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            description: r.get("description").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            stars: parse_num(r.get("star_count").unwrap_or(&Value::Null)) as u64,
            official: r.get("is_official").and_then(|x| x.as_bool()).unwrap_or(false),
        }).collect()
    }

    pub fn stack_action(&self, name: &str, action: &str) -> Result<(), String> {
        if !valid_name(name) {
            return Err("invalid stack name".into());
        }
        let mut ids = Vec::new();
        for c in self.containers() {
            if c.labels.get("com.docker.compose.project").map(|s| s == name).unwrap_or(false) {
                ids.push(c.id.clone());
            }
        }
        if ids.is_empty() {
            return Err("no containers for stack".into());
        }
        for id in &ids {
            let _ = self.container_action(id, action);
        }
        Ok(())
    }

    pub fn backup_container(&self, id: &str, req: &BackupReq) -> Result<BackupInfo, String> {
        if !valid_id(id) {
            return Err("invalid container id".into());
        }
        let Some(v) = get_json(&format!("/containers/{}/json", id)) else {
            return Err("container not found".into());
        };
        let name = v.get("Name").and_then(|x| x.as_str()).unwrap_or("").trim_start_matches('/').to_string();
        let image = v.get("Config").and_then(|c| c.get("Image")).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let kind = req.kind.clone().unwrap_or_else(|| "inspect".to_string());
        let backup_id = format!("dora-backup-{}-{}", id.chars().take(12).collect::<String>(), crate::collector::now() as i64);
        let mut info = BackupInfo {
            id: backup_id.clone(),
            container_id: id.to_string(),
            name: name.clone(),
            image: image.clone(),
            created: crate::collector::now() as i64,
            kind: kind.clone(),
            snapshot: v.clone(),
        };
        if kind == "commit" {
            let commit_req = CommitReq {
                repo: Some(format!("dora-backup/{}", name)),
                tag: Some("backup".to_string()),
                comment: Some("Dora backup before destructive action".to_string()),
                author: Some("dora".to_string()),
            };
            let image_id = self.commit_container(id, &commit_req)?;
            info.snapshot["backup_image_id"] = serde_json::json!(image_id);
            info.snapshot["backup_image"] = serde_json::json!(format!("dora-backup/{}:backup", name));
        }
        Ok(info)
    }

    pub fn restore_backup(&self, backup: &BackupInfo, req: &RestoreReq) -> Result<String, String> {
        let snap = &backup.snapshot;
        let image = snap.get("Config").and_then(|c| c.get("Image")).and_then(|x| x.as_str()).unwrap_or("").to_string();
        if image.is_empty() {
            return Err("backup has no image".into());
        }
        let name = req.name.clone().unwrap_or_else(|| format!("{}-restored", backup.name));
        if !valid_name(&name) {
            return Err("invalid name".into());
        }
        let mut body = serde_json::json!({
            "Image": image,
            "Labels": {"dora.managed": "true", "dora.restored_from": backup.id},
        });
        body["name"] = serde_json::json!(name);
        if let Some(cmd) = snap.get("Config").and_then(|c| c.get("Cmd")).and_then(|x| x.as_array()) {
            body["Cmd"] = serde_json::json!(cmd);
        }
        if let Some(env) = snap.get("Config").and_then(|c| c.get("Env")).and_then(|x| x.as_array()) {
            body["Env"] = serde_json::json!(env);
        }
        if let Some(pb) = snap.get("HostConfig").and_then(|h| h.get("PortBindings")).and_then(|x| x.as_object()) {
            body["HostConfig"]["PortBindings"] = serde_json::json!(pb);
        }
        if let Some(binds) = snap.get("HostConfig").and_then(|h| h.get("Binds")).and_then(|x| x.as_array()) {
            body["HostConfig"]["Binds"] = serde_json::json!(binds);
        }
        if let Some(nm) = snap.get("HostConfig").and_then(|h| h.get("NetworkMode")).and_then(|x| x.as_str()) {
            body["HostConfig"]["NetworkMode"] = serde_json::json!(nm);
        }
        if let Some(rp) = snap.get("HostConfig").and_then(|h| h.get("RestartPolicy")).and_then(|x| x.as_object()) {
            body["HostConfig"]["RestartPolicy"] = serde_json::json!(rp);
        }
        let Some((status, resp)) = http_request("POST", "/containers/create", Some(&body.to_string())) else {
            return Err("docker socket unavailable".into());
        };
        if status != 201 {
            return Err(format!("restore failed (HTTP {})", status));
        }
        let new_id = serde_json::from_slice::<Value>(&resp)
            .ok()
            .and_then(|v| v.get("Id").and_then(|x| x.as_str()).map(|s| s.to_string()))
            .ok_or_else(|| String::from("no container id"))?;
        let _ = self.container_action(&new_id, "start");
        Ok(new_id)
    }

    pub fn stacks(&self) -> Vec<StackInfo> {
        let mut by_stack: std::collections::BTreeMap<String, Vec<ContainerInfo>> = std::collections::BTreeMap::new();
        for c in self.containers() {
            if let Some(stack) = c.labels.get("com.docker.compose.project") {
                by_stack.entry(stack.clone()).or_default().push(c);
            }
        }
        by_stack.into_iter().map(|(name, containers)| StackInfo { name, containers }).collect()
    }

    pub fn stack_yaml(&self, name: &str) -> Option<String> {
        if !valid_name(name) {
            return None;
        }
        let mut services: Vec<String> = Vec::new();
        for c in self.containers() {
            if c.labels.get("com.docker.compose.project").map(|s| s == name).unwrap_or(false) {
                let Some(d) = self.inspect_container(&c.id) else { continue };
                let svc = c.name.strip_prefix(&format!("{}-", name)).unwrap_or(&c.name).to_string();
                let mut lines = vec![format!("  {}:", svc), format!("    image: {}", d.image)];
                if !d.ports.is_empty() {
                    lines.push("    ports:".to_string());
                    for p in &d.ports {
                        let (cont, host) = p.split_once("->").unwrap_or((p.as_str(), p.as_str()));
                        lines.push(format!("      - '{}:{}'", host, cont));
                    }
                }
                if !d.env.is_empty() {
                    lines.push("    environment:".to_string());
                    for e in &d.env {
                        lines.push(format!("      - '{}'", e.replace('\'', "''")));
                    }
                }
                if !d.volumes.is_empty() {
                    lines.push("    volumes:".to_string());
                    for v in &d.volumes {
                        lines.push(format!("      - '{}'", v.replace('\'', "''")));
                    }
                }
                if !d.networks.is_empty() {
                    lines.push("    networks:".to_string());
                    for n in &d.networks {
                        lines.push(format!("      - {}", n));
                    }
                }
                if d.restart_policy != "no" && !d.restart_policy.is_empty() {
                    lines.push(format!("    restart: {}", d.restart_policy));
                }
                if !d.cmd.is_empty() {
                    lines.push(format!("    command: {}", d.cmd.join(" ")));
                }
                services.push(lines.join("\n"));
            }
        }
        if services.is_empty() {
            return None;
        }
        Some(format!("services:\n{}", services.join("\n")))
    }

    fn valid_port_spec(p: &str) -> bool {
    let parts: Vec<&str> = p.split(':').collect();
    if parts.len() != 2 {
        return false;
    }
    let Ok(h) = parts[0].parse::<u64>() else { return false };
    let Ok(c) = parts[1].parse::<u64>() else { return false };
    h >= 1 && h <= 65535 && c >= 1 && c <= 65535
}

    fn valid_volume_spec(v: &str) -> bool {
    let parts: Vec<&str> = v.split(':').collect();
    parts.len() == 2 && !parts[0].is_empty() && !parts[1].is_empty()
}

    fn validate_stack_yaml(yaml: &str) -> StackValidateResp {
    let mut errors: Vec<String> = Vec::new();
    let mut services: Vec<String> = Vec::new();
    let doc: serde_yaml::Value = match serde_yaml::from_str(yaml) {
        Ok(d) => d,
        Err(e) => return StackValidateResp { ok: false, errors: vec![format!("invalid YAML: {}", e)], services: vec![] },
    };
    let Some(services_map) = doc.get("services").and_then(|s| s.as_mapping()) else {
        return StackValidateResp { ok: false, errors: vec!["YAML has no services".into()], services: vec![] };
    };
    if services_map.is_empty() {
        errors.push("services is empty".into());
    }
    for (svc_name, svc) in services_map {
        let Some(svc_name) = svc_name.as_str() else {
            errors.push("service name is not a string".into());
            continue;
        };
        services.push(svc_name.to_string());
        if !valid_name(svc_name) {
            errors.push(format!("service '{}' has invalid name", svc_name));
        }
        let Some(svc_map) = svc.as_mapping() else {
            errors.push(format!("service '{}' is not a mapping", svc_name));
            continue;
        };
        match svc_map.get("image").and_then(|x| x.as_str()) {
            Some(img) if !img.is_empty() && img.len() <= 512 => {}
            _ => errors.push(format!("service '{}' has no image", svc_name)),
        }
        if let Some(cmd) = svc_map.get("command") {
            match cmd {
                serde_yaml::Value::String(s) if !s.is_empty() => {}
                serde_yaml::Value::Sequence(seq) if !seq.is_empty() && seq.iter().all(|c| c.as_str().is_some()) => {}
                _ => errors.push(format!("service '{}' has invalid command", svc_name)),
            }
        }
        if let Some(env) = svc_map.get("environment") {
            match env {
                serde_yaml::Value::Sequence(seq) => {
                    for e in seq {
                        match e {
                            serde_yaml::Value::String(s) if s.contains('=') => {}
                            serde_yaml::Value::Mapping(m) => {
                                for (k, v) in m {
                                    if !(k.as_str().is_some() && v.as_str().is_some()) {
                                        errors.push(format!("service '{}' has non-string environment entry", svc_name));
                                    }
                                }
                            }
                            _ => errors.push(format!("service '{}' has invalid environment entry", svc_name)),
                        }
                    }
                }
                serde_yaml::Value::Mapping(m) => {
                    for (k, v) in m {
                        if !(k.as_str().is_some() && v.as_str().is_some()) {
                            errors.push(format!("service '{}' has non-string environment entry", svc_name));
                        }
                    }
                }
                _ => errors.push(format!("service '{}' has invalid environment", svc_name)),
            }
        }
        if let Some(ports) = svc_map.get("ports") {
            match ports {
                serde_yaml::Value::Sequence(seq) => {
                    for p in seq {
                        match p.as_str() {
                            Some(s) if Self::valid_port_spec(s) => {}
                            _ => errors.push(format!("service '{}' has invalid port '{:?}'", svc_name, p)),
                        }
                    }
                }
                _ => errors.push(format!("service '{}' has invalid ports", svc_name)),
            }
        }
        if let Some(vols) = svc_map.get("volumes") {
            match vols {
                serde_yaml::Value::Sequence(seq) => {
                    for v in seq {
                        match v.as_str() {
                            Some(s) if Self::valid_volume_spec(s) => {}
                            _ => errors.push(format!("service '{}' has invalid volume '{:?}'", svc_name, v)),
                        }
                    }
                }
                _ => errors.push(format!("service '{}' has invalid volumes", svc_name)),
            }
        }
        if let Some(nets) = svc_map.get("networks") {
            match nets {
                serde_yaml::Value::Sequence(seq) => {
                    for n in seq {
                        match n.as_str() {
                            Some(s) if valid_name(s) => {}
                            _ => errors.push(format!("service '{}' has invalid network '{:?}'", svc_name, n)),
                        }
                    }
                }
                serde_yaml::Value::String(s) if valid_name(s) => {}
                _ => errors.push(format!("service '{}' has invalid networks", svc_name)),
            }
        }
        if let Some(rp) = svc_map.get("restart_policy").and_then(|x| x.as_str()) {
            if !["no", "always", "unless-stopped", "on-failure"].contains(&rp) {
                errors.push(format!("service '{}' has invalid restart_policy '{}'", svc_name, rp));
            }
        }
    }
    StackValidateResp { ok: errors.is_empty(), errors, services }
}

pub fn validate_stack(&self, req: &StackValidateReq) -> StackValidateResp {
    Self::validate_stack_yaml(&req.yaml)
}

pub fn deploy_stack(&self, req: &StackDeployReq) -> Result<Vec<String>, String> {
        if !valid_name(&req.name) {
            return Err("invalid stack name".into());
        }
        let validation = Self::validate_stack_yaml(&req.yaml);
        if !validation.ok {
            return Err(validation.errors.join("; "));
        }
        let doc: serde_yaml::Value = serde_yaml::from_str(&req.yaml).map_err(|e| format!("invalid YAML: {}", e))?;
        let Some(services) = doc.get("services").and_then(|s| s.as_mapping()) else {
            return Err("YAML has no services".into());
        };
        if req.redeploy.unwrap_or(false) {
            let _ = self.stack_action(&req.name, "stop");
            for c in self.containers() {
                if c.labels.get("com.docker.compose.project").map(|s| s == &req.name).unwrap_or(false) {
                    let _ = self.container_action(&c.id, "remove");
                }
            }
        }
        let mut created = Vec::new();
        for (svc_name, svc) in services {
            let Some(svc_name) = svc_name.as_str() else { continue };
            let Some(image) = svc.get("image").and_then(|x| x.as_str()) else {
                return Err(format!("service {} has no image", svc_name));
            };
            let mut create_req = CreateContainerReq {
                image: image.to_string(),
                name: Some(format!("{}-{}", req.name, svc_name)),
                command: None,
                env: None,
                ports: None,
                volumes: None,
                network: None,
                restart_policy: Some("unless-stopped".to_string()),
            };
            if let Some(cmd) = svc.get("command").and_then(|c| c.as_sequence()) {
                let mut cmd_out = Vec::new();
                for c in cmd {
                    if let serde_yaml::Value::String(s) = c {
                        cmd_out.push(s.clone());
                    }
                }
                if !cmd_out.is_empty() {
                    create_req.command = Some(cmd_out);
                }
            }
            if let Some(env) = svc.get("environment").and_then(|e| e.as_sequence()) {
                let mut envs = Vec::new();
                for e in env {
                    match e {
                        serde_yaml::Value::String(s) => envs.push(s.clone()),
                        serde_yaml::Value::Mapping(m) => {
                            for (k, v) in m {
                                if let (serde_yaml::Value::String(k), serde_yaml::Value::String(v)) = (k, v) {
                                    envs.push(format!("{}={}", k, v));
                                }
                            }
                        }
                        _ => {}
                    }
                }
                if !envs.is_empty() {
                    create_req.env = Some(envs);
                }
            }
            if let Some(ports) = svc.get("ports").and_then(|p| p.as_sequence()) {
                let mut ports_out = Vec::new();
                for p in ports {
                    if let serde_yaml::Value::String(s) = p {
                        ports_out.push(s.clone());
                    }
                }
                if !ports_out.is_empty() {
                    create_req.ports = Some(ports_out);
                }
            }
            if let Some(vols) = svc.get("volumes").and_then(|v| v.as_sequence()) {
                let mut vols_out = Vec::new();
                for v in vols {
                    if let serde_yaml::Value::String(s) = v {
                        vols_out.push(s.clone());
                    }
                }
                if !vols_out.is_empty() {
                    create_req.volumes = Some(vols_out);
                }
            }
            if let Some(net) = svc.get("networks").and_then(|n| n.as_sequence()).and_then(|s| s.first()).and_then(|x| x.as_str()) {
                create_req.network = Some(net.to_string());
            }
            let id = self.create_container(&create_req)?;
            // Tag the container with the compose project label via inspect is not
            // possible after creation; start it and record the id.
            let _ = self.container_action(&id, "start");
            created.push(id);
        }
        Ok(created)
    }
}
