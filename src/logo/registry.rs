pub struct Logo {
    pub name: &'static str,
    pub big: &'static str,
    pub small: Option<&'static str>,
}

pub static LOGOS: &[Logo] = &[
    Logo {
        name: "alpine",
        big: include_str!("../../ascii/big/alpine.txt"),
        small: Some(include_str!("../../ascii/small/alpine.txt")),
    },
    Logo {
        name: "arch",
        big: include_str!("../../ascii/big/arch.txt"),
        small: Some(include_str!("../../ascii/small/arch.txt")),
    },
    Logo {
        name: "cachyos",
        big: include_str!("../../ascii/big/cachyos.txt"),
        small: Some(include_str!("../../ascii/small/cachyos.txt")),
    },
    Logo {
        name: "debian",
        big: include_str!("../../ascii/big/debian.txt"),
        small: Some(include_str!("../../ascii/small/debian.txt")),
    },
    Logo {
        name: "elementary",
        big: include_str!("../../ascii/big/elementary.txt"),
        small: None,
    },
    Logo {
        name: "endeavouros",
        big: include_str!("../../ascii/big/endeavouros.txt"),
        small: Some(include_str!("../../ascii/small/endeavouros.txt")),
    },
    Logo {
        name: "fedora",
        big: include_str!("../../ascii/big/fedora.txt"),
        small: Some(include_str!("../../ascii/small/fedora.txt")),
    },
    Logo {
        name: "garuda",
        big: include_str!("../../ascii/big/garuda.txt"),
        small: Some(include_str!("../../ascii/small/garuda.txt")),
    },
    Logo {
        name: "gentoo",
        big: include_str!("../../ascii/big/gentoo.txt"),
        small: Some(include_str!("../../ascii/small/gentoo.txt")),
    },
    Logo {
        name: "kali",
        big: include_str!("../../ascii/big/kali.txt"),
        small: Some(include_str!("../../ascii/small/kali.txt")),
    },
    Logo {
        name: "kubuntu",
        big: include_str!("../../ascii/big/kubuntu.txt"),
        small: None,
    },
    Logo {
        name: "linuxmint",
        big: include_str!("../../ascii/big/linuxmint.txt"),
        small: Some(include_str!("../../ascii/small/linuxmint.txt")),
    },
    Logo {
        name: "lubuntu",
        big: include_str!("../../ascii/big/lubuntu.txt"),
        small: None,
    },
    Logo {
        name: "macos",
        big: include_str!("../../ascii/big/macos.txt"),
        small: Some(include_str!("../../ascii/small/macos.txt")),
    },
    Logo {
        name: "manjaro",
        big: include_str!("../../ascii/big/manjaro.txt"),
        small: Some(include_str!("../../ascii/small/manjaro.txt")),
    },
    Logo {
        name: "nixos",
        big: include_str!("../../ascii/big/nixos.txt"),
        small: Some(include_str!("../../ascii/small/nixos.txt")),
    },
    Logo {
        name: "opensuse",
        big: include_str!("../../ascii/big/opensuse.txt"),
        small: Some(include_str!("../../ascii/small/opensuse.txt")),
    },
    Logo {
        name: "popos",
        big: include_str!("../../ascii/big/popos.txt"),
        small: Some(include_str!("../../ascii/small/popos.txt")),
    },
    Logo {
        name: "truenas-scale",
        big: include_str!("../../ascii/big/truenas-scale.txt"),
        small: None,
    },
    Logo {
        name: "ubuntu",
        big: include_str!("../../ascii/big/ubuntu.txt"),
        small: Some(include_str!("../../ascii/small/ubuntu.txt")),
    },
    Logo {
        name: "void",
        big: include_str!("../../ascii/big/void.txt"),
        small: None,
    },
    Logo {
        name: "zorin",
        big: include_str!("../../ascii/big/zorin.txt"),
        small: None,
    },
];

pub fn logo_by_name(name: &str) -> Option<&'static Logo> {
    let name = normalize(name);
    LOGOS.iter().find(|logo| normalize(logo.name) == name)
}

pub fn detect_logo() -> Option<&'static str> {
    #[cfg(target_os = "macos")]
    {
        return Some("macos");
    }

    #[cfg(target_os = "linux")]
    {
        let contents = std::fs::read_to_string("/etc/os-release").ok()?;

        let id = os_release_value(&contents, "ID");
        let id_like = os_release_value(&contents, "ID_LIKE");
        let pretty_name = os_release_value(&contents, "PRETTY_NAME");

        if let Some(id) = id {
            if let Some(name) = resolve_distro(&id) {
                return Some(name);
            }
        }

        if let Some(ids) = id_like {
            for id in ids.split_whitespace() {
                if let Some(name) = resolve_distro(id) {
                    return Some(name);
                }
            }
        }

        if let Some(pretty_name) = pretty_name {
            return resolve_distro(&pretty_name);
        }
    }

    #[allow(unreachable_code)]
    None
}

fn resolve_distro(value: &str) -> Option<&'static str> {
    let id = normalize(value);

    let name = match id.as_str() {
        "archlinux" => "arch",
        "linuxmint" | "mint" => "linuxmint",
        "pop" | "popos" | "poposlinux" => "popos",
        "opensuseleap" | "opensusetumbleweed" | "suse" => "opensuse",
        "endeavouros" => "endeavouros",
        "elementaryos" => "elementary",
        "kali linux" => "kali",
        "truenas" | "truenasscale" => "truenas-scale",
        other => other,
    };

    logo_by_name(name).map(|logo| logo.name)
}

fn os_release_value(contents: &str, key: &str) -> Option<String> {
    contents.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;

        if name != key {
            return None;
        }

        Some(value.trim().trim_matches('"').trim_matches('\'').to_owned())
    })
}

fn normalize(value: &str) -> String {
    value
        .to_ascii_lowercase()
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_is_not_empty() {
        assert!(!LOGOS.is_empty());
    }

    #[test]
    fn every_logo_has_big_variant() {
        for logo in LOGOS {
            assert!(!logo.big.trim().is_empty(), "Empty big logo: {}", logo.name);
        }
    }

    #[test]
    fn logo_lookup_works() {
        assert!(logo_by_name("arch").is_some());
        assert!(logo_by_name("Arch Linux").is_none());
        assert!(logo_by_name("truenas-scale").is_some());
    }

    #[test]
    fn small_logo_fallback_is_available() {
        let logo = logo_by_name("elementary").unwrap();

        assert!(logo.small.is_none());
        assert!(!logo.big.is_empty());
    }
}
