# KikoConf - Simple way to load configurations

---
## Usage

---

Download and add crate
```
cargo add KikoConf
```

First we need to create our config manager
```rust
let config_manager = ConfigLoader::builder()
        .build();
```

We have optional values to provide

| Field     | Default Value | Description                                                                                                                                       |
|-----------|---------------|---------------------------------------------------------------------------------------------------------------------------------------------------|
| file_type | TOML          | Decides extension file the loader will look for, for default value it will be .toml                                                               |
| file_name | config        | Decides the name of configuration file, by default it will be config                                                                              |
| folder    | none          | Decided the folder the configuration file will be in, so if none is provided folder will sit in for example for windows in %APPDATA% destinastion |

Below we have example with all data provided

```rust
let config_manager = ConfigLoader::builder()
        .file_name("configuration_file")
        .file_type(FileType::TOML)
        .folder("MyBeautifulApp")
        .build();
```

To create default configuration we need this code

```rust
let values: HashMap<String, String> = HashMap::new();
config_manager.create_configuration(
true,
Some(values)
);
```
For now the library operates only on simple configuration files with key and value

Below we have example with some predefined values
```rust
let mut values: HashMap<String, String> = HashMap::new();
    values.insert("port".to_string(), "3423".to_string());
    values.insert("timeout".to_string(), "30000".to_string());
    values.insert("name".to_string(), "MyFavouriteApp".to_string());
    config_manager.create_configuration(
        true,
        Some(values)
    );
```

This will create configuration file in path (Windows example) %APPDATA%/MyBeautifulApp with data
```toml
name = MyFavouriteApp
timeout = 30000
port = 3423
```

To load configuration we use
```rust
let loaded_values = config_manager.load();
```

If u need to know where your configuration file is use
```rust
config_manager.get_configuration_path()
```

---
## Contribution

--- 

As this is one of my first projects in rust I'm happy to accept any contributions, propositions what to update / fix or add.


