//! The TypeScript contract: `client/src/generated/protocol.ts` holds every
//! action the client can send (`ClientAction`), every event the server emits (`ServerEvent`) and
//! the types they use, generated from the Rust types with `ts-rs`.
//!
//! The test compares the committed file with a fresh generation and fails when they differ;
//! `WL_UPDATE_BINDINGS=1 cargo test -p waxlab-ui bindings` rewrites it.

use std::any::TypeId;
use std::collections::{BTreeMap, HashSet};
use std::sync::OnceLock;
use ts_rs::{Config, TypeVisitor, TS};

/// Collects the declaration of every named type reachable from the roots
struct Collect<'a> {
    cfg: &'a Config,
    seen: HashSet<TypeId>,
    decls: BTreeMap<String, String>,
    /// Names given to two different types (one declaration would hide the other)
    clashes: Vec<String>,
}

impl TypeVisitor for Collect<'_> {
    fn visit<T: TS + 'static + ?Sized>(&mut self) {
        if !self.seen.insert(TypeId::of::<T>()) {
            return;
        }
        // Named (derived) types are declared; built-ins and wrappers only lead to their contents
        if T::output_path().is_some() {
            let name = T::ident(self.cfg);
            let decl = format!("export {}", T::decl(self.cfg));
            if let Some(old) = self.decls.insert(name.clone(), decl.clone()) {
                if old != decl {
                    self.clashes.push(name);
                }
            }
        }
        T::visit_dependencies(self);
        T::visit_generics(self);
    }
}

pub(crate) struct Union {
    name: &'static str,
    doc: &'static str,
    members: Vec<String>,
}

/// The contents of `protocol.ts`, and the type names that clash
pub(crate) fn generate() -> (String, Vec<String>) {
    let cfg = Config::new().with_large_int("number");
    let mut c = Collect {
        cfg: &cfg,
        seen: HashSet::new(),
        decls: BTreeMap::new(),
        clashes: vec![],
    };
    let mut actions = Union {
        name: "ClientAction",
        doc: "Every message the client can send",
        members: vec![],
    };
    let mut events = Union {
        name: "ServerEvent",
        doc: "Every message the server can send",
        members: vec![],
    };
    macro_rules! root {
        ($u:expr, $($t:ty),* $(,)?) => {$(
            c.visit::<$t>();
            $u.members.push(<$t as TS>::ident(&cfg));
        )*};
    }
    root!(
        actions,
        super::explorer::Action,
        super::autotag::Action,
        super::analyzer::Action,
        super::library::Action,
        super::edit::Action,
        super::converter::Action,
        super::playlists::Action,
        super::player::Action,
        super::system::Action,
        super::stream::Action,
        super::loudness::Action,
        super::renamer::Action,
        super::stems::Action,
        super::tags::Action,
        super::transfer::Action,
        super::tooljobs::Action,
        super::standardize::Action,
        super::export::Action,
    );
    root!(
        events,
        waxlab_app::events::CommonEvent,
        waxlab_app::explorer::ExplorerEvent,
        waxlab_app::explorer_info::ExplorerInfoEvent,
        waxlab_app::transfer::TransferEvent,
        waxlab_app::converter::ConverterEvent,
        waxlab_app::renamer::RenamerEvent,
        waxlab_app::loudness::LoudnessEvent,
        waxlab_app::repair::RepairEvent,
        waxlab_app::analyzer::AnalyzerEvent,
        waxlab_app::scan::ScanEvent,
        waxlab_app::stems::StemsEvent,
        waxlab_app::player::PlayerEvent,
        waxlab_app::autotag::AutotagEvent,
        waxlab_app::system::SystemEvent,
        waxlab_app::playlists::PlaylistEvent,
        waxlab_app::edit::EditEvent,
        waxlab_app::library::LibraryEvent,
        waxlab_app::track_waves::TrackWavesEvent,
        waxlab_app::stream::StreamEvent,
        waxlab_app::tags::TagsEvent,
        waxlab_app::tooljobs::ToolJobsEvent,
        waxlab_app::standardize::StandardizeEvent,
        waxlab_app::export::ExportEvent,
    );
    // Answers of the HTTP routes (not websocket messages)
    c.visit::<crate::streaming::AudioInfo>();
    // Held as JSON in the message of a sync's log rows (the interface words it)
    c.visit::<waxlab_app::export::ExportNote>();
    // Typed by name in `InitInfo` (the interface crate owns it)
    c.visit::<crate::StartContext>();

    let mut out = String::from(
        "// Generated from the Rust types by `waxlab-ui` (handlers::bindings, ts-rs). Do not edit:\n\
         // run `WL_UPDATE_BINDINGS=1 cargo test -p waxlab-ui bindings` after changing a message.\n\n",
    );
    for u in [&actions, &events] {
        out.push_str(&format!(
            "/** {} */\nexport type {} = {};\n\n",
            u.doc,
            u.name,
            u.members.join(" | ")
        ));
    }
    for decl in c.decls.values() {
        out.push_str(decl);
        out.push_str("\n\n");
    }
    out.truncate(out.trim_end().len());
    out.push('\n');
    let version = fingerprint(&out);
    out.push_str(&format!(
        "\n/** Fingerprint of this contract; `init` carries the server's (`protocolVersion`) */\n\
         export const PROTOCOL_VERSION = \"{version}\";\n"
    ));
    (out, c.clashes)
}

/// FNV-1a (64 bits) of the contract text: any change to a message changes it, on every OS
fn fingerprint(text: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.replace("\r\n", "\n").bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// The fingerprint of the contract this server speaks (computed once)
pub(crate) fn protocol_version() -> &'static str {
    static VERSION: OnceLock<String> = OnceLock::new();
    VERSION.get_or_init(|| {
        let (text, _) = generate();
        let body = text.split("\n/** Fingerprint").next().unwrap_or_default().to_string();
        fingerprint(&body)
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    fn path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../client/src/generated/protocol.ts")
    }

    #[test]
    fn bindings_are_up_to_date() {
        let (fresh, _) = super::generate();
        let path = path();
        if std::env::var_os("WL_UPDATE_BINDINGS").is_some() {
            // Writing a file of the repository, on request: the generated contract
            #[allow(clippy::disallowed_methods)]
            {
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(&path, &fresh).unwrap();
            }
            return;
        }
        let committed = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
        assert!(
            committed == fresh,
            "client/src/generated/protocol.ts is out of date: run `WL_UPDATE_BINDINGS=1 cargo test -p waxlab-ui bindings`"
        );
    }

    /// 4.5: the version the server sends in `init` is the one written in the generated file
    #[test]
    fn protocol_version_matches_the_generated_constant() {
        let (fresh, _) = super::generate();
        let line = format!("export const PROTOCOL_VERSION = \"{}\";", super::protocol_version());
        assert!(fresh.contains(&line), "{line} not in the generated contract");
    }

    /// R-032: two Rust types with the same name (`TrackMatch` of the tagger and of the streaming
    /// crate) became one TypeScript type, and the client was checked against the wrong one
    #[test]
    fn r032_no_two_types_share_a_name() {
        let (_, clashes) = super::generate();
        assert!(
            clashes.is_empty(),
            "types exported under the same name (rename one with #[ts(rename)]): {clashes:?}"
        );
    }
}

/// 5.2: every error code the backend can send has a message in each interface language
#[cfg(test)]
mod error_translations {
    #[test]
    fn every_error_code_is_translated_in_english_and_portuguese() {
        // The interface texts, one file per feature and language (6.4)
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../client/src/i18n");
        let read = |lang: &str| std::fs::read_to_string(dir.join(lang).join("errors.ts")).unwrap();
        let (en, pt) = (read("en"), read("pt-BR"));
        for code in waxlab_app::errors::CODES {
            let key = format!("'errors.{code}':");
            assert!(en.contains(&key), "{key} missing in English");
            assert!(pt.contains(&key), "{key} missing in Portuguese");
        }
    }
}
