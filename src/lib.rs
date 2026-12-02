use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

pub enum FileType {
    TOML()
}

fn translate_file_type_into_string(filetype: FileType) -> String {
    match filetype {
        FileType::TOML() => String::from(".toml")
    }
}

pub fn check_if_configuration_file_exists(file_name: Option<String>, file_type: Option<FileType>) -> bool {
    let config_path = determine_configuration_path(file_name, file_type);
    config_path.exists()
}

fn determine_configuration_path(file_name: Option<String>, file_type: Option<FileType>) -> PathBuf {
    let determined_name = if file_name.is_some() { file_name.unwrap() } else { "config".parse().unwrap() };
    let file_type_unwrapped = if file_type.is_some() { file_type.unwrap() } else { FileType::TOML() };
    let determined_type = translate_file_type_into_string(file_type_unwrapped);
    let config_path = dirs::config_dir()
        .unwrap()
        .join("devtools")
        .join(determined_name.as_str().to_owned() + determined_type.as_str());

    config_path
}

pub fn create_configuration(file_name: Option<String>, file_type: Option<FileType>, recreate: bool, values: Option<HashMap<String, String>>) {
    let config_path = determine_configuration_path(file_name, file_type);
    if config_path.exists() {
        if recreate {
            fs::remove_file(&config_path.as_path())
                .expect(&*("The path".to_owned() + config_path.as_path().to_str().unwrap() + " is unreachable!"));
        }
        else {
            return;
        }
    }


    fs::write(&config_path.as_path(), "")
        .expect(&*("The path".to_owned() + config_path.as_path().to_str().unwrap() + " is unreachable!"));

    if values.is_some() {
        let unwrapped_values = values.unwrap();
        for (key, value) in unwrapped_values {
            let entry = key + " = " + &*value;
            fs::write(&config_path.as_path(), entry)
                .expect(&*("The path".to_owned() + config_path.as_path().to_str().unwrap() + " is unreachable!"));
        }
    }
}


pub fn load_configuration(file_name: Option<String>, file_type: Option<FileType>) -> HashMap<String, String> {
    let config_path = determine_configuration_path(file_name, file_type);
    let config_str = fs::read_to_string(&config_path).unwrap();
    println!("{}", config_str);
    let config: HashMap<String, String> = HashMap::new();
    config
}
