use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// Empreinte du build frontend actuellement déployé (hash du manifest Vite).
/// Le frontend la compare à intervalles réguliers à celle de sa propre version
/// pour détecter qu'une nouvelle version de l'application est disponible.
pub fn app_version() -> String {
    let manifest = laravel::config().app.public_path("build/manifest.json");

    match std::fs::read(manifest) {
        Ok(bytes) => {
            let mut hasher = DefaultHasher::new();
            bytes.hash(&mut hasher);
            format!("{:016x}", hasher.finish())
        }
        Err(_) => "unknown".to_string(),
    }
}
