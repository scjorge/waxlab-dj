//! The TypeScript contract (phase 4, ADR 006): `client/src/generated/protocol.ts` holds every
//! action the client can send (`ClientAction`), every event the server emits (`ServerEvent`) and
//! the types they use, generated from the Rust types with `ts-rs`.
//!
//! The test compares the committed file with a fresh generation and fails when they differ;
//! `WL_UPDATE_BINDINGS=1 cargo test -p waxlab-ui bindings` rewrites it.

use std::any::TypeId;
use std::collections::{BTreeMap, HashSet};
use ts_rs::{Config, TypeVisitor, TS};

/// Collects the declaration of every named type reachable from the roots
struct Collect<'a> {
    cfg: &'a Config,
    seen: HashSet<TypeId>,
    decls: BTreeMap<String, String>,
}

impl TypeVisitor for Collect<'_> {
    fn visit<T: TS + 'static + ?Sized>(&mut self) {
        if !self.seen.insert(TypeId::of::<T>()) {
            return;
        }
        // Named (derived) types are declared; built-ins and wrappers only lead to their contents
        if T::output_path().is_some() {
            let name = T::ident(self.cfg);
            self.decls.insert(name, format!("export {}", T::decl(self.cfg)));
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

/// The contents of `protocol.ts`
pub(crate) fn generate() -> String {
    let cfg = Config::new().with_large_int("number");
    let mut c = Collect {
        cfg: &cfg,
        seen: HashSet::new(),
        decls: BTreeMap::new(),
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
    root!(actions, super::explorer::Action);
    root!(
        events,
        waxlab_app::events::CommonEvent,
        waxlab_app::explorer::ExplorerEvent,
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
        waxlab_app::stream::StreamEvent,
        waxlab_app::tags::TagsEvent,
    );
    // Answers of the HTTP routes (not websocket messages)
    c.visit::<crate::streaming::AudioInfo>();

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
    out
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    fn path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../client/src/generated/protocol.ts")
    }

    #[test]
    fn bindings_are_up_to_date() {
        let fresh = super::generate();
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
}
