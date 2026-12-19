from cases_storybook_ui_harness.context import StorybookUiHarness
from cases_storybook_ui_harness.text import write_text
from cases_storybook_ui_harness_public_options.temporary_storybook_repo import (
    TemporaryStorybookRepo,
    add_option_page,
)


class RejectsModalOverlayPlacementWithoutStorybookOptionMethods:
    def test_rejects_modal_overlay_placement_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/disclosure/modal_overlay.rs",
                "impl ModalOverlay { pub fn placement(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "modal-overlay: public option `pub fn placement` "
                "missing Storybook Inspector option `placement`",
                failures,
            )

    def test_rejects_workspace_tab_actions_without_storybook_options(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/structured/workspace_tab_bar/actions.rs",
                "enum WorkspaceTabBarAction { AddTab, CloseTab, MoveTab, OpenOverflow }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "tabs: public option `AddTab` "
                "missing Storybook Inspector option `tabs.add`",
                failures,
            )
            self.assertIn(
                "tabs: public option `CloseTab` "
                "missing Storybook Inspector option `tabs.close`",
                failures,
            )
            self.assertIn(
                "tabs: public option `MoveTab` "
                "missing Storybook Inspector option `tabs.move`",
                failures,
            )
            self.assertIn(
                "tabs: public option `OpenOverflow` "
                "missing Storybook Inspector option `tabs.overflow`",
                failures,
            )

    def test_rejects_workspace_tab_active_scroll_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/structured/workspace_tab_bar/scroll.rs",
                "impl WorkspaceTabScrollPlanner { pub fn follow_active() {} }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "tabs: public option `pub fn follow_active` "
                "missing Storybook Inspector option `tabs.active_scroll`",
                failures,
            )

    def test_rejects_skeleton_public_option_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/atom/skeleton/types.rs",
                "pub enum SkeletonShape { Line { thickness: f32 } }\n"
                "impl Skeleton { pub fn aspect_ratio(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "skeleton: public option `pub fn aspect_ratio` "
                "missing Storybook Inspector option `skeleton.aspect_ratio`",
                failures,
            )

    def test_rejects_skeleton_cluster_reduced_motion_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/skeleton_cluster.rs",
                "impl SkeletonCluster { pub fn reduced_motion(mut self) -> Self { self } }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "skeleton-cluster: public option `pub fn reduced_motion` "
                "missing Storybook Inspector option `skeleton_cluster.reduced_motion`",
                failures,
            )

    def test_rejects_attachment_kind_without_storybook_option(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/attachment_chip/types.rs",
                "pub enum AttachmentKind { File, Image }\n",
            )

            failures = StorybookUiHarness(root).failures()

            self.assertIn(
                "attachment-chip: public option `pub enum AttachmentKind` "
                "missing Storybook Inspector option `attachment.kind`",
                failures,
            )

    def test_rejects_attachment_content_options_without_storybook_options(self) -> None:
        with TemporaryStorybookRepo() as root:
            write_text(
                root / "crates/katana-ui-core/src/molecule/attachment_chip/model.rs",
                "impl AttachmentChip {\n"
                "pub fn new(kind: AttachmentKind, name: impl Into<String>) -> Self { todo!() }\n"
                "pub fn meta(mut self, value: AttachmentMeta) -> Self { self }\n"
                "pub fn thumbnail(mut self, value: AttachmentThumbnail) -> Self { self }\n"
                "}\n",
            )

            failures = StorybookUiHarness(root).failures()

            for public_option, inspector_option in [
                ("pub fn new(kind: AttachmentKind, name:", "attachment.name"),
                ("pub fn meta", "attachment.meta"),
                ("pub fn thumbnail", "attachment.thumbnail"),
            ]:
                self.assertIn(
                    f"attachment-chip: public option `{public_option}` "
                    f"missing Storybook Inspector option `{inspector_option}`",
                    failures,
                )
