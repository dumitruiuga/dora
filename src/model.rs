use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct CpuInfo {
    pub total: f64,
    pub per_core: Vec<f64>,
    pub freq_mhz: Vec<Option<f64>>,
    pub model: String,
    pub cores: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct MemInfo {
    pub total: u64,
    pub used: u64,
    pub available: u64,
    pub buffers: u64,
    pub cached: u64,
    pub swap_total: u64,
    pub swap_used: u64,
    pub percent: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiskInfo {
    pub device: String,
    pub mount: String,
    pub total: u64,
    pub used: u64,
    pub avail: u64,
    pub percent: f64,
    pub read_bps: f64,
    pub write_bps: f64,
    pub read_iops: f64,
    pub write_iops: f64,
    pub health: Option<DiskHealth>,
}

// SMART / SSD health for one physical device (from `smartctl -j` when
// available, else sysfs). All fields are optional: a device may not
// support SMART, or the tool may be missing inside the container.
#[derive(Debug, Clone, Serialize)]
pub struct DiskHealth {
    pub device: String,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub kind: Option<String>, // "SSD" | "HDD" | "NVMe"
    pub firmware: Option<String>,
    pub smart_status: Option<String>, // "PASSED" | "FAILED" | "UNKNOWN"
    pub power_on_hours: Option<u64>,
    pub power_cycles: Option<u64>,
    pub temperature_c: Option<f64>,
    pub wear_percent: Option<f64>, // remaining life, 0-100 (SSD/NVMe)
    pub total_written_bytes: Option<u64>,
    pub total_read_bytes: Option<u64>,
    pub bad_sectors: Option<u64>,
    pub uncorrectable_errors: Option<u64>,
    pub source: String, // "smartctl" | "sysfs"
}

#[derive(Debug, Clone, Serialize)]
pub struct NetInfo {
    pub iface: String,
    pub rx_bps: f64,
    pub tx_bps: f64,
    pub rx_total: u64,
    pub tx_total: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ThermalInfo {
    pub name: String,
    pub temp_c: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: f64,
    pub mem_bytes: u64,
    pub mem_percent: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct HostSnapshot {
    pub ts: f64,
    pub hostname: String,
    pub os: String,
    pub kernel: String,
    pub uptime_s: u64,
    pub load1: f64,
    pub load5: f64,
    pub load15: f64,
    pub cpu: CpuInfo,
    pub mem: MemInfo,
    pub disks: Vec<DiskInfo>,
    pub net: Vec<NetInfo>,
    pub temps: Vec<ThermalInfo>,
    pub processes: Vec<ProcessInfo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GpuInfo {
    pub name: String,
    pub temp_c: Option<f64>,
    pub util_pct: Option<f64>,
    pub mem_used_mib: Option<f64>,
    pub mem_total_mib: Option<f64>,
    pub power_w: Option<f64>,
    pub power_limit_w: Option<f64>,
    pub clock_sm_mhz: Option<f64>,
    pub clock_mem_mhz: Option<f64>,
    pub fan_pct: Option<f64>,
    pub source: String,
    pub ts: f64,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct GpuStats {
    pub temp_min: Option<f64>,
    pub temp_max: Option<f64>,
    pub util_min: Option<f64>,
    pub util_max: Option<f64>,
    pub mem_min_pct: Option<f64>,
    pub mem_max_pct: Option<f64>,
    pub samples: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ContainerInfo {
    pub id: String,
    pub name: String,
    pub image: String,
    pub state: String,
    pub status: String,
    pub created: i64,
    pub ports: Vec<String>,
    pub cpu_pct: f64,
    pub mem_bytes: u64,
    pub mem_limit: u64,
    pub mem_pct: f64,
    pub net_rx: u64,
    pub net_tx: u64,
    pub block_read: u64,
    pub block_write: u64,
    pub pids: u64,
    pub labels: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct DockerInfo {
    pub server_version: String,
    pub api_version: String,
    pub ncpu: u64,
    pub mem_total: u64,
    pub containers_running: u64,
    pub containers_total: u64,
    pub images: u64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct HistoryPoint {
    pub ts: f64,
    pub cpu: f64,
    pub mem_pct: f64,
    pub rx_bps: f64,
    pub tx_bps: f64,
    pub gpu_temp: Option<f64>,
    pub gpu_util: Option<f64>,
    pub gpu_mem_pct: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Snapshot {
    pub ts: f64,
    pub host: Option<HostSnapshot>,
    pub gpu: Option<GpuInfo>,
    pub gpu_stats: GpuStats,
    pub docker: DockerInfo,
    pub containers: Vec<ContainerInfo>,
    pub history: Vec<HistoryPoint>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FilesResponse {
    pub path: String,
    pub parent: Option<String>,
    pub entries: Vec<FileEntry>,
    pub error: Option<String>,
}

// --- Management (Portainer-like) ---

#[derive(Debug, Clone, Serialize)]
pub struct ImageInfo {
    pub id: String,
    pub repo_tags: Vec<String>,
    pub repo_digests: Vec<String>,
    pub size: u64,
    pub created: i64,
    pub labels: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct VolumeInfo {
    pub name: String,
    pub driver: String,
    pub created_at: String,
    pub mountpoint: String,
    pub labels: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NetworkInfo {
    pub id: String,
    pub name: String,
    pub driver: String,
    pub scope: String,
    pub internal: bool,
    pub attachable: bool,
    pub containers: u64,
    pub labels: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StackInfo {
    pub name: String,
    pub containers: Vec<ContainerInfo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ContainerDetail {
    pub id: String,
    pub name: String,
    pub image: String,
    pub state: String,
    pub status: String,
    pub created: i64,
    pub ports: Vec<String>,
    pub labels: std::collections::HashMap<String, String>,
    pub env: Vec<String>,
    pub cmd: Vec<String>,
    pub entrypoint: Vec<String>,
    pub networks: Vec<String>,
    pub volumes: Vec<String>,
    pub restart_policy: String,
    pub raw: serde_json::Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImageDetail {
    pub id: String,
    pub repo_tags: Vec<String>,
    pub repo_digests: Vec<String>,
    pub size: u64,
    pub created: i64,
    pub architecture: String,
    pub os: String,
    pub author: String,
    pub comment: String,
    pub env: Vec<String>,
    pub cmd: Vec<String>,
    pub entrypoint: Vec<String>,
    pub working_dir: String,
    pub exposed_ports: Vec<String>,
    pub labels: std::collections::HashMap<String, String>,
    pub raw: serde_json::Value,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RenameContainerReq {
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateContainerReq {
    pub image: String,
    pub name: Option<String>,
    pub command: Option<Vec<String>>,
    pub env: Option<Vec<String>>,
    pub ports: Option<Vec<String>>,
    pub volumes: Option<Vec<String>>,
    pub network: Option<String>,
    pub restart_policy: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExecReq {
    pub cmd: Vec<String>,
    pub tty: Option<bool>,
    pub stdin: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BuildImageReq {
    pub dockerfile: String,
    pub files: Option<std::collections::HashMap<String, String>>,
    pub tag: Option<String>,
    pub args: Option<std::collections::HashMap<String, String>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateImageReq {
    pub from_image: String,
    pub repo: Option<String>,
    pub tag: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateVolumeReq {
    pub name: String,
    pub driver: Option<String>,
    pub labels: Option<std::collections::HashMap<String, String>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateNetworkReq {
    pub name: String,
    pub driver: Option<String>,
    pub internal: Option<bool>,
    pub attachable: Option<bool>,
    pub labels: Option<std::collections::HashMap<String, String>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StackDeployReq {
    pub name: String,
    pub yaml: String,
    pub redeploy: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StackValidateReq {
    pub yaml: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct StackValidateResp {
    pub ok: bool,
    pub errors: Vec<String>,
    pub services: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProcessRow {
    pub pid: String,
    pub command: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateContainerReq {
    pub restart_policy: Option<String>,
    pub cpu_shares: Option<u64>,
    pub memory: Option<u64>,
    pub memory_swap: Option<u64>,
    pub stop_timeout: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DuplicateReq {
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImageHistoryEntry {
    pub id: String,
    pub created: i64,
    pub created_by: String,
    pub size: u64,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct VolumeUsage {
    pub size: u64,
    pub refcount: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct VolumeDetail {
    pub name: String,
    pub driver: String,
    pub driver_opts: std::collections::HashMap<String, String>,
    pub created_at: String,
    pub mountpoint: String,
    pub usage: Option<VolumeUsage>,
    pub labels: std::collections::HashMap<String, String>,
    pub raw: serde_json::Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct NetworkContainer {
    pub id: String,
    pub name: String,
    pub ipv4_address: String,
    pub ipv6_address: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NetworkDetail {
    pub id: String,
    pub name: String,
    pub driver: String,
    pub scope: String,
    pub internal: bool,
    pub attachable: bool,
    pub ipam: serde_json::Value,
    pub containers: Vec<NetworkContainer>,
    pub labels: std::collections::HashMap<String, String>,
    pub raw: serde_json::Value,
}

#[derive(Debug, Clone, Serialize)]
pub struct UsageEntry {
    pub total: u64,
    pub active: u64,
    pub size: u64,
    pub reclaimable: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiskUsage {
    pub images: UsageEntry,
    pub containers: UsageEntry,
    pub volumes: UsageEntry,
    pub build_cache: UsageEntry,
}

#[derive(Debug, Clone, Serialize)]
pub struct RegistrySearchResult {
    pub name: String,
    pub description: String,
    pub stars: u64,
    pub official: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TagReq {
    pub repo: String,
    pub tag: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CommitReq {
    pub repo: Option<String>,
    pub tag: Option<String>,
    pub comment: Option<String>,
    pub author: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConnectReq {
    pub container: String,
    pub aliases: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupInfo {
    pub id: String,
    pub container_id: String,
    pub name: String,
    pub image: String,
    pub created: i64,
    pub kind: String,
    pub snapshot: serde_json::Value,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BackupReq {
    pub kind: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RestoreReq {
    pub name: Option<String>,
}
