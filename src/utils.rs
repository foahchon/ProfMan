pub fn get_human_readable_size(size: u64) -> String {
    match size {
        0..1024 => format!("{} bytes", size),
        1024..1048576 => format!("{:.1}KB", size as f64 / 1024_f64),
        1048576..1073741824 => format!("{:.1}MB", size as f64 / 1048576_f64),
        _ => format!("{:.1}GB", size as f64 / 1073741824_f64),
    }
}
