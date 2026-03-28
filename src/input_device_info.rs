use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct InputDeviceInfo {
    pub name: String,
    pub path: PathBuf,
    pub product: u16,
    pub vendor: u16,
}

impl InputDeviceInfo {
    pub fn matches(&self, filter: &str) -> bool {
        // Check exact matches for explicit selection
        if self.path.as_os_str() == filter || self.name == filter {
            return true;
        }
        // eventXX shorthand for /dev/input/eventXX
        if filter.starts_with("event") && self.path.file_name().expect("every device path has a file name") == filter {
            return true;
        }
        if filter.starts_with("ids:") {
            let args = filter.split(':').collect::<Vec<&str>>();
            if args.len() == 3 {
                let vid = u16::from_str_radix(args[1].trim_start_matches("0x"), 16).unwrap_or(0);
                let pid = u16::from_str_radix(args[2].trim_start_matches("0x"), 16).unwrap_or(0);
                match (vid, pid) {
                    (0, 0) => {}
                    (v, 0) if v == self.vendor => {
                        return true;
                    }
                    (0, p) if p == self.product => {
                        return true;
                    }
                    (v, p) if v == self.vendor && p == self.product => {
                        return true;
                    }
                    (_, _) => {}
                }
            }
        }
        // Allow partial matches for device names
        if self.name.contains(filter) {
            return true;
        }
        // Match udev symlinks to actual physical device path
        if Path::new(filter).is_absolute() {
            if let Ok(resolved_filter) = std::fs::canonicalize(filter) {
                if self.path == resolved_filter {
                    return true;
                }
            }
        }

        #[cfg(feature = "udev")]
        {
            if filter.starts_with("props:") {
                #[cfg(target_os = "linux")]
                {
                    use std::fs::metadata;
                    use std::os::linux::fs::MetadataExt;
                    use udev::DeviceType;

                    if let Ok(meta) = metadata(&self.path) {
                        let args = filter.split(':').collect::<Vec<&str>>();
                        if args.len() == 3 {
                            if let Ok(ud) = udev::Device::from_devnum(DeviceType::Character, meta.st_rdev()) {
                                for _ in 0..10 {
                                    if ud.is_initialized() {
                                        break;
                                    }
                                    std::thread::sleep(std::time::Duration::from_millis(10));
                                }
                                let props = ud.properties();
                                for p in props.filter(|p| p.name() == args[1]) {
                                    if p.value() == args[2] {
                                        return true;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        false
    }
}
