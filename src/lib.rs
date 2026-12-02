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

pub fn check_if_configuration_file_exists(file_name: Option<String>, file_type: Option<FileType>, folder_name: Option<String>) -> bool {
    let config_path = determine_configuration_path(file_name, file_type, folder_name);
    config_path.exists()
}

fn determine_configuration_folder(folder_name: String) -> PathBuf {
    let folder_path = dirs::config_dir()
        .unwrap()
        .join(folder_name);

    folder_path
}

fn determine_configuration_path(file_name: Option<String>, file_type: Option<FileType>, folder_name: Option<String>) -> PathBuf {
    let determined_name = if file_name.is_some() { file_name.unwrap() } else { "config".parse().unwrap() };
    let file_type_unwrapped = if file_type.is_some() { file_type.unwrap() } else { FileType::TOML() };
    let determined_type = translate_file_type_into_string(file_type_unwrapped);
    let config_path = dirs::config_dir()
        .unwrap()
        .join(if folder_name.is_some() { folder_name.unwrap() } else { "".to_string() })
        .join(determined_name.as_str().to_owned() + determined_type.as_str());

    println!("Determined configuration path: {:?}", config_path);
    config_path
}

pub fn create_configuration(file_name: Option<String>, file_type: Option<FileType>, recreate: bool, values: Option<HashMap<String, String>>, folder_name: Option<String>) {
    let config_path = determine_configuration_path(file_name, file_type, folder_name.clone());
    if config_path.exists() {
        if recreate {
            fs::remove_file(&config_path.as_path())
                .expect(&*("The path".to_owned() + config_path.as_path().to_str().unwrap() + " is unreachable!"));
        }
        else {
            return;
        }
    }

    if folder_name.is_some() {
        let folder_path = determine_configuration_folder(folder_name.unwrap());
        if !folder_path.exists() {
            fs::create_dir(folder_path.as_path()).expect(&*("The path".to_owned() + folder_path.as_path().to_str().unwrap() + " is unreachable!"))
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

pub fn load_configuration(file_name: Option<String>, file_type: Option<FileType>, folder_name: Option<String>) -> HashMap<String, String> {
    let config_path = determine_configuration_path(file_name, file_type, folder_name);
    let loaded_config_to_str = fs::read_to_string(&config_path).unwrap();
    println!("Loaded {}", loaded_config_to_str);
    let mut config: HashMap<String, String> = HashMap::new();
    let config_split_to_lines = loaded_config_to_str.split("\n");
    let mut vec: Vec<String> = vec![];

    for line in config_split_to_lines {
        let line_split_into_parts = line.split(" = ");
        for part in line_split_into_parts {
            vec.push(part.to_string());
        }
    }

    let mut counter = 0;
    while counter < vec.len() {
        let key = <String as Clone>::clone(&vec[counter]);
        let value = <String as Clone>::clone(&vec[counter + 1]);
        config.insert(key, value);
        counter += 2;
    }

    config
}
