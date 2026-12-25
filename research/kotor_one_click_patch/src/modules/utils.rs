use std::path::Path;

pub fn find_kotor_installations() -> Vec<String> {
    let mut installations = Vec::new();

    // Common installation paths
    let common_paths = vec![
        "C:/Program Files (x86)/LucasArts/Knights of the Old Republic",
        "C:/Program Files/LucasArts/Knights of the Old Republic",
        "C:/GOG Games/Knights of the Old Republic",
        "C:/Steam/steamapps/common/Knights of the Old Republic",
    ];

    for path in common_paths {
        if Path::new(path).exists() {
            let exe_path = Path::new(path).join("swkotor.exe");
            if exe_path.exists() {
                installations.push(path.to_string());
            }
        }
    }

    installations
}

pub fn validate_game_directory(path: &str) -> bool {
    let exe_path = Path::new(path).join("swkotor.exe");
    let ini_path = Path::new(path).join("swkotor.ini");

    exe_path.exists() && ini_path.exists()
}
