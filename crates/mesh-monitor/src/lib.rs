use sysinfo::System;

#[derive(Clone, Debug)]
pub struct LocalResources {
    pub cpu_usage_percent: f32,
    pub logical_cpu_threads: usize,
    pub total_memory_bytes: u64,
    pub available_memory_bytes: u64,
}

pub fn sample_local_resources() -> LocalResources {
    let mut system = System::new_all();
    system.refresh_cpu();
    system.refresh_memory();
    LocalResources {
        cpu_usage_percent: system.global_cpu_info().cpu_usage(),
        logical_cpu_threads: system.cpus().len(),
        total_memory_bytes: system.total_memory(),
        available_memory_bytes: system.available_memory(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_sample_is_bounded_and_has_available_threads() {
        let sample = sample_local_resources();
        assert!(sample.cpu_usage_percent.is_finite());
        assert!((0.0..=100.0).contains(&sample.cpu_usage_percent));
        assert!(sample.logical_cpu_threads > 0);
        assert!(sample.total_memory_bytes > 0);
        assert!(sample.available_memory_bytes <= sample.total_memory_bytes);
    }
}
