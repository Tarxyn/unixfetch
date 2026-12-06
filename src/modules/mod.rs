pub mod cpu;
pub mod hostname;
pub mod kernel;
pub mod memory;
pub mod os;
pub mod session;
pub mod uptime;

#[derive(Debug, Default)]
pub struct SystemInfo {
    pub os: Option<String>,
    pub kernel: Option<String>,
    pub hostname: Option<String>,
    pub uptime: Option<String>,
    pub cpu: Option<String>,
    pub memory: Option<String>,
    pub shell: Option<String>,
    pub terminal: Option<String>,
    pub desktop: Option<String>,
}

impl SystemInfo {
    pub fn collect() -> Self {
        Self {
            os: os::collect(),
            kernel: kernel::collect(),
            hostname: hostname::collect(),
            uptime: uptime::collect(),
            cpu: cpu::collect(),
            memory: memory::collect(),
            shell: session::shell(),
            terminal: session::terminal(),
            desktop: session::desktop(),
        }
    }
}
