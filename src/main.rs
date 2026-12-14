#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() -> eframe::Result {
    let mut args = std::env::args_os().skip(1);
    if let Some(flag) = args.next()
        && (flag == "--check-plant" || flag == "--check-catalog")
    {
        let Some(dir) = args.next() else {
            eprintln!("Specify the folder to check");
            std::process::exit(2);
        };
        let path = std::path::Path::new(&dir);
        let result = if flag == "--check-plant" {
            miyawaki::catalog::check_plant(path).map(|p| format!("{} ({})", p.name, p.id))
        } else {
            miyawaki::catalog::Catalog::from_directory(path)
                .map(|c| format!("{} plants", c.plants.len()))
        };
        match result {
            Ok(label) => println!("Valid: {label}"),
            Err(error) => {
                eprintln!("{error}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }
    miyawaki::gui::Gui::run()
}
