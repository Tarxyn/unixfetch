pub fn collect() -> Option<String> {
    crate::system::read_os_release()
        .or_else(|| crate::system::read_trimmed("/proc/sys/kernel/ostype"))
}
