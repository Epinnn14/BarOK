//! Sweep: what takes up the disk, and the caches and build folders that tools make again when they need them.
//!
//! The rules for what counts as junk and which places are never touched come from eay-sweep by EAY Corp
//! (https://github.com/Eay-Core/eay-sweep, MIT), reduced to what is found on Windows. Paths are read with
//! either separator and in any case, as Windows does.

/// A kind of folder that is safe to clean.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub enum Kind {
    // The dependencies and build output of one project.
    NodeModules,
    RustTarget,
    ComposerVendor,
    DartBuild,
    GradleBuild,
    ElixirBuild,
    PythonVenv,
    PythonCache,
    JsBuildCache,
    OtherBuild,
    // Caches of package managers, fetched again when needed.
    NpmCache,
    YarnCache,
    PnpmStore,
    PipCache,
    GoCache,
    GradleCache,
    MavenRepo,
    CargoRegistry,
    PubCache,
    // What Windows, browsers and Electron apps keep for a while.
    Temp,
    CrashDumps,
    BrowserCache,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::NodeModules => "node_modules",
            Kind::RustTarget => "Rust target/",
            Kind::ComposerVendor => "Composer vendor/",
            Kind::DartBuild => "Dart / Flutter build",
            Kind::GradleBuild => "Gradle build",
            Kind::ElixirBuild => "Elixir _build / deps",
            Kind::PythonVenv => "Python virtualenv",
            Kind::PythonCache => "Python cache",
            Kind::JsBuildCache => "JS build cache",
            Kind::OtherBuild => "Other build output",
            Kind::NpmCache => "npm cache",
            Kind::YarnCache => "Yarn cache",
            Kind::PnpmStore => "pnpm store",
            Kind::PipCache => "pip cache",
            Kind::GoCache => "Go build & module cache",
            Kind::GradleCache => "Gradle caches",
            Kind::MavenRepo => "Maven repository",
            Kind::CargoRegistry => "Cargo registry",
            Kind::PubCache => "Dart pub cache",
            Kind::Temp => "Windows Temp",
            Kind::CrashDumps => "Crash dumps",
            Kind::BrowserCache => "Browser & Electron caches",
        }
    }
    /// The folder itself stays, because programs expect it: only what is in it goes.
    pub fn contents_only(self) -> bool {
        matches!(self, Kind::Temp | Kind::CrashDumps | Kind::BrowserCache)
    }
    /// Chosen at first: caches nobody misses. Build folders of projects wait to be chosen.
    pub fn chosen_at_first(self) -> bool {
        self.contents_only()
    }
    /// The colour of its mark, as in eay-sweep: Rust orange, JavaScript yellow, Python blue and so on.
    pub fn hue(self) -> u32 {
        match self {
            Kind::RustTarget | Kind::CargoRegistry => 0xDE6B35,
            Kind::NodeModules | Kind::NpmCache | Kind::YarnCache | Kind::PnpmStore | Kind::JsBuildCache => 0xE8C547,
            Kind::PythonVenv | Kind::PythonCache | Kind::PipCache => 0x3F87E0,
            Kind::DartBuild | Kind::PubCache => 0x2BB7F6,
            Kind::GoCache => 0x29BEB0,
            Kind::GradleBuild | Kind::GradleCache | Kind::MavenRepo => 0x3FA672,
            Kind::ComposerVendor | Kind::ElixirBuild => 0x8F6FF0,
            Kind::Temp | Kind::CrashDumps | Kind::BrowserCache | Kind::OtherBuild => 0xC98A3C,
        }
    }
}

/// Project files that decide whether a folder with a common name is build output.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Markers(u16);

impl Markers {
    pub const CARGO_TOML: Markers = Markers(1);
    pub const COMPOSER_JSON: Markers = Markers(1 << 1);
    pub const PUBSPEC_YAML: Markers = Markers(1 << 2);
    pub const MIX_EXS: Markers = Markers(1 << 3);
    pub const GRADLE: Markers = Markers(1 << 4);
    pub const CMAKE_LISTS: Markers = Markers(1 << 5);
    pub const PYVENV_CFG: Markers = Markers(1 << 6);

    pub fn of_file(name: &str) -> Markers {
        match name.to_ascii_lowercase().as_str() {
            "cargo.toml" => Self::CARGO_TOML,
            "composer.json" => Self::COMPOSER_JSON,
            "pubspec.yaml" => Self::PUBSPEC_YAML,
            "mix.exs" => Self::MIX_EXS,
            "build.gradle" | "build.gradle.kts" | "settings.gradle" | "settings.gradle.kts" => Self::GRADLE,
            "cmakelists.txt" => Self::CMAKE_LISTS,
            "pyvenv.cfg" => Self::PYVENV_CFG,
            _ => Markers(0),
        }
    }
    pub fn contains(self, other: Markers) -> bool {
        other.0 != 0 && self.0 & other.0 == other.0
    }
    pub fn insert(&mut self, other: Markers) {
        self.0 |= other.0;
    }
}

fn parts(path: &str) -> impl DoubleEndedIterator<Item = &str> {
    path.split(['/', '\\']).filter(|p| !p.is_empty())
}

/// What kind of junk the folder at `path` is, if any. `siblings` are the project files next to it, `contents`
/// those directly in it. Common names (`target`, `vendor`, `build`, `.gradle`) only count beside their project
/// file, so Go's `vendor/` that is part of the code, or `~/.gradle` with its credentials, are never taken.
pub fn classify(path: &str, siblings: Markers, contents: Markers) -> Option<Kind> {
    let mut up = parts(path).rev().map(str::to_ascii_lowercase);
    let name = up.next()?;
    let parent = up.next().unwrap_or_default();
    let grandparent = up.next().unwrap_or_default();
    use Kind::*;
    let kind = match (name.as_str(), parent.as_str(), grandparent.as_str()) {
        ("node_modules", ..) => NodeModules,
        ("target", ..) if siblings.contains(Markers::CARGO_TOML) => RustTarget,
        ("vendor", ..) if siblings.contains(Markers::COMPOSER_JSON) => ComposerVendor,
        (".dart_tool", ..) => DartBuild,
        ("build", ..) if siblings.contains(Markers::PUBSPEC_YAML) => DartBuild,
        ("build" | ".gradle", ..) if siblings.contains(Markers::GRADLE) => GradleBuild,
        ("_build" | "deps", ..) if siblings.contains(Markers::MIX_EXS) => ElixirBuild,
        ("venv" | ".venv" | "env" | ".env", ..) if contents.contains(Markers::PYVENV_CFG) => PythonVenv,
        ("__pycache__" | ".pytest_cache" | ".mypy_cache" | ".ruff_cache" | ".tox", ..) => PythonCache,
        (".next" | ".nuxt" | ".turbo" | ".parcel-cache" | ".svelte-kit" | ".angular", ..) => JsBuildCache,
        ("build", ..) if siblings.contains(Markers::CMAKE_LISTS) => OtherBuild,
        (".stack-work" | "dist-newstyle" | "zig-cache" | ".zig-cache" | ".terraform", ..) => OtherBuild,
        (n, ..) if n.starts_with("cmake-build-") => OtherBuild,
        ("_cacache", ".npm", _) | ("npm-cache", "local", _) => NpmCache,
        ("cache", "yarn", _) => YarnCache,
        ("store", "pnpm", _) => PnpmStore,
        ("cache", "pip", _) => PipCache,
        ("go-build", "local", _) | ("mod", "pkg", "go") => GoCache,
        ("caches", ".gradle", _) => GradleCache,
        ("repository", ".m2", _) => MavenRepo,
        ("registry", ".cargo", _) => CargoRegistry,
        ("hosted", ".pub-cache", _) | ("hosted", "cache", "pub") => PubCache,
        ("temp", "local", _) => Temp,
        ("crashdumps", "local", _) => CrashDumps,
        ("code cache" | "gpucache" | "shadercache" | "grshadercache" | "cache_data" | "cacheddata" | "dawncache" | "dawngraphitecache" | "dawnwebgpucache", ..) => BrowserCache,
        _ => return None,
    };
    Some(kind)
}

fn normal(path: &str) -> String {
    let norm = path.replace('\\', "/").to_ascii_lowercase();
    let norm = norm.strip_prefix("//?/").unwrap_or(&norm);
    match norm.as_bytes() {
        [_, b':', ..] => norm[2..].to_string(),
        _ => norm.to_string(),
    }
}

/// Places that are never cleaned, whatever their name: drives and the folders right in them, and what is
/// [`off_limits`].
pub fn protected(path: &str) -> bool {
    parts(&normal(path)).count() < 2 || off_limits(path)
}

/// Places that are not even looked into: Windows, programs, and folders with keys in them.
pub fn off_limits(path: &str) -> bool {
    let norm = normal(path);
    let norm = norm.as_str();
    ["/windows", "/program files", "/programdata", "/system", "/usr", "/bin", "/etc", "/var"].iter().any(|p| norm == *p || norm.starts_with(&format!("{p}/")) || norm.starts_with(&format!("{p} ")))
        || parts(norm).any(|s| matches!(s, ".ssh" | ".gnupg" | ".aws" | ".kube" | "keychains"))
}

/// One folder that was found, and how big it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub kind: Kind,
    pub path: String,
    pub bytes: u64,
}

/// All folders of one kind.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Group {
    pub kind: Kind,
    pub folders: Vec<(String, u64)>,
    pub bytes: u64,
}

/// The folders of each kind together, biggest kind first, biggest folder first; empty ones left out.
pub fn group(found: Vec<Found>) -> Vec<Group> {
    let mut groups: Vec<Group> = vec![];
    for f in found.into_iter().filter(|f| f.bytes > 0) {
        match groups.iter_mut().find(|g| g.kind == f.kind) {
            Some(g) => {
                g.bytes += f.bytes;
                g.folders.push((f.path, f.bytes));
            }
            None => groups.push(Group { kind: f.kind, bytes: f.bytes, folders: vec![(f.path, f.bytes)] }),
        }
    }
    for g in &mut groups {
        g.folders.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    }
    groups.sort_by(|a, b| b.bytes.cmp(&a.bytes).then(a.kind.cmp(&b.kind)));
    groups
}

/// What was found, to be kept on the disk until the next look.
pub fn save(groups: &[Group]) -> String {
    serde_json::to_string(groups).unwrap_or_default()
}
/// What was kept; nothing if it cannot be read, as after a change of this format.
pub fn load(text: &str) -> Vec<Group> {
    serde_json::from_str(text).unwrap_or_default()
}

/// The roots to look in, without those inside another one.
pub fn roots(mut all: Vec<String>) -> Vec<String> {
    let key = |p: &str| p.replace('/', "\\").trim_end_matches('\\').to_ascii_lowercase();
    all.retain(|p| !p.trim().is_empty());
    all.sort_by_key(|p| key(p).len());
    let mut out: Vec<String> = vec![];
    for p in all {
        let k = key(&p);
        if !out.iter().any(|o| {
            let o = key(o);
            k == o || k.starts_with(&format!("{o}\\"))
        }) {
            out.push(p);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(path: &str, siblings: Markers) -> Option<Kind> {
        classify(path, siblings, Markers::default())
    }

    #[test]
    fn plain_names_are_enough() {
        assert_eq!(kind(r"C:\p\web\node_modules", Markers::default()), Some(Kind::NodeModules));
        assert_eq!(kind("/p/x/__pycache__", Markers::default()), Some(Kind::PythonCache));
        assert_eq!(kind(r"C:\p\x\.dart_tool", Markers::default()), Some(Kind::DartBuild));
        assert_eq!(kind(r"C:\p\x\cmake-build-debug", Markers::default()), Some(Kind::OtherBuild));
        assert_eq!(kind(r"C:\p\x\src", Markers::default()), None);
    }

    #[test]
    fn common_names_need_their_project() {
        assert_eq!(kind(r"C:\p\a\target", Markers::CARGO_TOML), Some(Kind::RustTarget));
        assert_eq!(kind(r"C:\p\a\target", Markers::default()), None);
        assert_eq!(kind(r"C:\p\a\vendor", Markers::COMPOSER_JSON), Some(Kind::ComposerVendor));
        assert_eq!(kind(r"C:\p\a\vendor", Markers::default()), None);
        assert_eq!(kind(r"C:\p\a\build", Markers::GRADLE), Some(Kind::GradleBuild));
        assert_eq!(kind(r"C:\p\a\build", Markers::default()), None);
        assert_eq!(kind(r"C:\Users\me\.gradle", Markers::default()), None);
        assert_eq!(classify(r"C:\p\a\.venv", Markers::default(), Markers::PYVENV_CFG), Some(Kind::PythonVenv));
        assert_eq!(kind(r"C:\p\a\.venv", Markers::default()), None);
        let mut m = Markers::default();
        m.insert(Markers::of_file("Cargo.toml"));
        assert!(m.contains(Markers::CARGO_TOML) && !m.contains(Markers::GRADLE));
    }

    #[test]
    fn caches_of_windows_by_where_they_are() {
        let none = Markers::default();
        assert_eq!(kind(r"C:\Users\me\AppData\Local\Temp", none), Some(Kind::Temp));
        assert_eq!(kind(r"C:\Users\me\AppData\Local\CrashDumps", none), Some(Kind::CrashDumps));
        assert_eq!(kind(r"C:\Users\me\AppData\Local\npm-cache", none), Some(Kind::NpmCache));
        assert_eq!(kind(r"C:\Users\me\AppData\Local\pip\cache", none), Some(Kind::PipCache));
        assert_eq!(kind(r"C:\Users\me\AppData\Local\Yarn\Cache", none), Some(Kind::YarnCache));
        assert_eq!(kind(r"C:\Users\me\AppData\Local\go-build", none), Some(Kind::GoCache));
        assert_eq!(kind(r"C:\Users\me\.cargo\registry", none), Some(Kind::CargoRegistry));
        assert_eq!(kind(r"C:\Users\me\AppData\Local\Pub\Cache\hosted", none), Some(Kind::PubCache));
        assert_eq!(kind(r"C:\Users\me\AppData\Local\Google\Chrome\User Data\Default\Code Cache", none), Some(Kind::BrowserCache));
        assert_eq!(kind(r"C:\Users\me\AppData\Roaming\discord\Cache\Cache_Data", none), Some(Kind::BrowserCache));
        assert_eq!(kind(r"C:\Users\me\stuff\mod", none), None);
        assert_eq!(kind(r"C:\Users\me\Temp", none), None);
        assert!(Kind::Temp.contents_only() && !Kind::NodeModules.contents_only());
    }

    #[test]
    fn windows_programs_and_keys_are_never_touched() {
        for p in [r"C:\Windows\System32", r"c:\windows", r"D:\Program Files (x86)\App\node_modules", "C:/ProgramData/x", r"\\?\C:\Windows\x", r"C:\Users\a\.ssh\id", r"C:\", r"C:\Users"] {
            assert!(protected(p), "{p}");
        }
        for p in [r"C:\Users\a\web\node_modules", r"C:\Users\a\AppData\Local\Temp", r"C:\Belajar\Github Random\BarOK\target", r"C:\Users\a\Windowsy\x"] {
            assert!(!protected(p), "{p}");
        }
        // A drive and the folders in it are looked into, never cleaned.
        assert!(!off_limits(r"C:\Users") && protected(r"C:\Users"));
        assert!(off_limits(r"C:\Program Files\x") && off_limits(r"C:\Users\a\.ssh"));
    }

    #[test]
    fn groups_biggest_first() {
        let f = |kind, path: &str, bytes| Found { kind, path: path.into(), bytes };
        let g = group(vec![f(Kind::NodeModules, "a", 5), f(Kind::Temp, "t", 20), f(Kind::NodeModules, "b", 9), f(Kind::PipCache, "p", 0)]);
        assert_eq!(g.len(), 2);
        assert_eq!((g[0].kind, g[0].bytes), (Kind::Temp, 20));
        assert_eq!(g[1].folders, vec![("b".to_string(), 9), ("a".to_string(), 5)]);
        assert_eq!(g[1].bytes, 14);
    }

    #[test]
    fn what_was_found_is_kept() {
        let g = group(vec![Found { kind: Kind::RustTarget, path: r"C:\p\target".into(), bytes: 7 }]);
        assert_eq!(load(&save(&g)), g);
        assert!(load("not json").is_empty() && load("").is_empty());
    }

    #[test]
    fn roots_inside_others_are_left_out() {
        let r = roots(vec![r"C:\Users\me\AppData\Local".into(), r"C:\Users\me".into(), r"C:\Users\me2".into(), r"C:\Belajar\".into(), "".into()]);
        assert_eq!(r, vec![r"C:\Belajar\".to_string(), r"C:\Users\me".into(), r"C:\Users\me2".into()]);
    }
}
