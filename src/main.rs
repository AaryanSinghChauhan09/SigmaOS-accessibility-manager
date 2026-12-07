use sigmaos_accessibility_manager::{AccessibilityManager, Feature, FeatureType};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/accessibility-manager.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/accessibility-manager.json"))
}

fn parse_kind(s: &str) -> FeatureType {
    match s {
        "screen-reader" => FeatureType::ScreenReader,
        "magnifier" => FeatureType::Magnifier,
        "high-contrast" => FeatureType::HighContrast,
        "tts" => FeatureType::TextToSpeech,
        "keyboard" => FeatureType::KeyboardNavigation,
        "voice" => FeatureType::VoiceControl,
        "braille" => FeatureType::BrailleDisplay,
        _ => FeatureType::ScreenReader,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands: add, remove, enable, disable, list, set-config, path");
        process::exit(1);
    }

    let mut mgr = AccessibilityManager::new(state_path())?;

    match args[1].as_str() {
        "add" => {
            if args.len() < 5 {
                eprintln!("Usage: {} add <id> <name> <kind>", args[0]);
                process::exit(1);
            }
            let feature = Feature {
                id: args[2].clone(),
                kind: parse_kind(&args[4]),
                name: args[3].clone(),
                description: String::new(),
                enabled: false,
                config: HashMap::new(),
            };
            mgr.add_feature(feature);
            mgr.save()?;
            println!("Feature added");
        }
        "remove" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove <id>", args[0]);
                process::exit(1);
            }
            mgr.remove_feature(&args[2])?;
            mgr.save()?;
            println!("Feature removed");
        }
        "enable" => {
            if args.len() < 3 {
                eprintln!("Usage: {} enable <id>", args[0]);
                process::exit(1);
            }
            mgr.enable_feature(&args[2])?;
            mgr.save()?;
            println!("Feature enabled");
        }
        "disable" => {
            if args.len() < 3 {
                eprintln!("Usage: {} disable <id>", args[0]);
                process::exit(1);
            }
            mgr.disable_feature(&args[2])?;
            mgr.save()?;
            println!("Feature disabled");
        }
        "list" => {
            for f in mgr.features.values() {
                println!(
                    "{} {} - {:?} - enabled: {}",
                    f.id, f.name, f.kind, f.enabled
                );
            }
        }
        "set-config" => {
            if args.len() < 5 {
                eprintln!("Usage: {} set-config <id> <key> <value>", args[0]);
                process::exit(1);
            }
            mgr.set_config(&args[2], args[3].clone(), args[4].clone())?;
            mgr.save()?;
            println!("Config set");
        }
        "path" => println!("{}", state_path().display()),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    }
    Ok(())
}
