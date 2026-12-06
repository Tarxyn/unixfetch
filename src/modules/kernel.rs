pub fn collect() -> Option<String> {
    crate::system::read_trimmed("/proc/sys/kernel/osrelease")
}
