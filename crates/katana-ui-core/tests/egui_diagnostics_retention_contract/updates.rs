use super::*;
use egui::accesskit::{Action, ActionRequest, NodeId, TreeId, TreeUpdate};
use katana_ui_core::molecule::{DiagnosticsGroupBy, DiagnosticsListOptions};

fn list(name: &str, second: bool, extra: &str) -> DiagnosticsList {
    let mut list = DiagnosticsList::new("Issues")
        .option(DiagnosticsListOptions {
            group_by: DiagnosticsGroupBy::Location,
            ..Default::default()
        })
        .scope("a", "One", "First")
        .scope("b", "Two", "Second")
        .item(item("only-a", "A", 1).scope("a"));
    if second {
        list = list.item(super::groups::grouped("key-left", name, "left").scope("b"));
    }
    list.item(super::groups::grouped("key-right", "Same", extra).scope("b"))
}

struct View {
    tree: TreeUpdate,
    pixels: String,
}
impl View {
    fn lookup(&self, label: &str) -> Vec<NodeId> {
        let mut matches = self
            .tree
            .nodes
            .iter()
            .filter(|(_, n)| n.label() == Some(label))
            .collect::<Vec<_>>();
        matches.sort_by(|(_, a), (_, b)| a.bounds().unwrap().y0.total_cmp(&b.bounds().unwrap().y0));
        matches.into_iter().map(|(id, _)| *id).collect()
    }
    fn node(&self, label: &str) -> NodeId {
        let ids = self.lookup(label);
        assert_eq!(
            ids.len(),
            1,
            "{label} in {:?}",
            self.tree
                .nodes
                .iter()
                .filter_map(|(_, n)| n.label())
                .collect::<Vec<_>>()
        );
        ids[0]
    }
}
fn show(
    ctx: &egui::Context,
    root: &mut EguiTextCommandSurfaceHostRoot,
    target: Option<NodeId>,
) -> View {
    let mut pixels = String::new();
    let events = target
        .into_iter()
        .map(|target_node| {
            egui::Event::AccessKitActionRequest(ActionRequest {
                action: Action::Click,
                target_tree: TreeId::ROOT,
                target_node,
                data: None,
            })
        })
        .collect();
    let mut full = ctx.run_ui(
        egui::RawInput {
            events,
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1280.0, 720.0),
            )),
            ..Default::default()
        },
        |ui| {
            pixels = root.show(ui).unwrap().record().rgba_hash().to_owned();
        },
    );
    full.textures_delta.clear();
    View {
        tree: full.platform_output.accesskit_update.unwrap(),
        pixels,
    }
}

#[test]
fn scope_and_group_survive_replacement_and_rename_then_expire_independently() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut current = root(list("Same", true, "old"));
    let initial = show(&ctx, &mut current, None);
    let selected = show(&ctx, &mut current, Some(initial.node("Second")));
    let groups = selected.lookup("− Same (1)");
    assert_eq!(groups.len(), 2);
    assert_ne!(groups[0], groups[1]);
    assert_ne!(initial.pixels, selected.pixels);
    selected.node("Error: 診断 left");
    selected.node("Error: 診断 old");
    show(&ctx, &mut current, Some(groups[0]));
    let folded = show(&ctx, &mut current, None);
    assert!(folded.lookup("Error: 診断 left").is_empty());
    folded.node("Error: 診断 old");
    assert_ne!(folded.pixels, selected.pixels);
    current
        .synchronize_with_lease(lease(2, list("Renamed", true, "new")))
        .unwrap();
    let next = show(&ctx, &mut current, None);
    assert_eq!(next.node("+ Renamed (1)"), groups[0]);
    assert_eq!(next.node("− Same (1)"), groups[1]);
    assert!(next.lookup("Error: 診断 old").is_empty());
    assert!(next.lookup("Error: 診断 left").is_empty());
    next.node("Error: 診断 new");
    assert_ne!(folded.pixels, next.pixels);
    current
        .synchronize_with_lease(lease(3, list("Renamed", false, "new")))
        .unwrap();
    let missing = show(&ctx, &mut current, None);
    missing.node("Error: 診断 new");
    current
        .synchronize_with_lease(lease(4, list("Renamed", true, "new")))
        .unwrap();
    let restored = show(&ctx, &mut current, None);
    restored.node("Error: 診断 left");
    show(&ctx, &mut current, Some(restored.node("− Renamed (1)")));
    let mut remaining = list("Renamed", true, "new");
    remaining.set_scopes([("a".to_string(), "One".to_string(), "First".to_string())]);
    current.synchronize_with_lease(lease(5, remaining)).unwrap();
    show(&ctx, &mut current, None).node("Error: 診断 only-a");
    current
        .synchronize_with_lease(lease(6, list("Renamed", true, "new")))
        .unwrap();
    let first = show(&ctx, &mut current, None);
    first.node("Error: 診断 only-a");
    let second = show(&ctx, &mut current, Some(first.node("Second")));
    second.node("+ Renamed (1)");
    let independent = show(&ctx, &mut root(list("Renamed", true, "new")), None);
    independent.node("Error: 診断 only-a");
    current.synchronize_with_lease(base_lease(7)).unwrap();
    current
        .synchronize_with_lease(lease(8, list("Renamed", true, "new")))
        .unwrap();
    let fresh = show(&ctx, &mut current, None);
    fresh.node("Error: 診断 only-a");
    let other = show(&ctx, &mut root(list("Renamed", true, "new")), None);
    other.node("Error: 診断 only-a");
    assert_eq!(fresh.pixels, other.pixels);
}

#[test]
fn removal_matches_a_root_that_never_received_the_deleted_item() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let new_list = || diagnostics([item("keep", "a", 1)]);
    let mut current = root(new_list().item(item("old", "a", 2)));
    let old = show(&ctx, &mut current, None);
    current
        .synchronize_with_lease(lease(2, new_list()))
        .unwrap();
    let updated = show(&ctx, &mut current, None);
    let reference = show(&ctx, &mut root(new_list()), None);
    assert_ne!(old.pixels, updated.pixels);
    assert_eq!(updated.pixels, reference.pixels);
}

#[test]
fn offscreen_groups_and_bulk_rows_do_not_affect_the_visible_frame() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let render = |last: &str| {
        let list = diagnostics((0..10).map(|index| {
            let id = if index == 9 {
                last.to_owned()
            } else {
                index.to_string()
            };
            item(&id, &id, 1).quickfix(katana_ui_core::molecule::DiagnosticAction::new(
                "fix", "Fix",
            ))
        }))
        .option(DiagnosticsListOptions {
            group_by: DiagnosticsGroupBy::Location,
            ..Default::default()
        });
        let mut root = root(list);
        let normal = show(&ctx, &mut root, None);
        normal.node("− 0 (1)");
        assert!(normal.lookup(&format!("− {last} (1)")).is_empty());
        show(&ctx, &mut root, Some(normal.node("一括修正のプレビュー")));
        let preview = show(&ctx, &mut root, None);
        preview.node("キャンセル");
        assert_ne!(normal.pixels, preview.pixels);
        (normal.pixels, preview.pixels)
    };
    assert_eq!(render("hidden-a"), render("hidden-b"));
}
