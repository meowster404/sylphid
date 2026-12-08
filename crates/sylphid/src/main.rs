use engine::EngineConfig;

fn main() {
    let config = EngineConfig::default();
    println!(
        "Sylphid Browser (Phase 0 skeleton) - initial_url={:?}",
        config.initial_url
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_initializes() {
        let config = EngineConfig::default();
        assert!(!config.private_mode);
    }
}
