

class AdapterContractChecks:
    def adapter_contract_failures(self, adapter, adapter_source, adapter_production_source):
        failures = []
        required_adapter_tokens = (
            "EguiTextCommandSurfaceAdapter",
            "EguiTextCommandSurface",
            "available_rect_before_wrap",
            "measure_toolbar",
            "show_floating_toolbar",
            "artifact_order_for_root",
            "show_search_strip",
            "root_bounds",
            "Vec<EguiTextCommandSurfaceChild>",
            "pub fn artifact_order(&self) -> &[EguiTextCommandSurfaceChild]",
            "EguiContextMenuAdapter",
            "with_context_menu",
            "synchronize_context_menu",
            "ArtifactPaintPlanRef::ContextMenu",
        )
        failures.extend(
            f"{self.relative(adapter)}: text-command adapter missing `{token}`"
            for token in required_adapter_tokens
            if token not in adapter_source
        )
        separate_children = (
            "toolbar: &mut CommandChromeToolbar",
            "floating: &mut FloatingCommandToolbar",
            "search: &mut CommandChromeSearchStrip",
        )
        failures.extend(
            f"{self.relative(adapter)}: public root API must retain `{token}` inside EguiTextCommandSurface"
            for token in separate_children
            if token in adapter_source
        )
        required_retained_tokens = (
            "pub struct EguiTextCommandSurface",
            "deferred_floating_toolbar",
            "with_floating_toolbar",
            "surface: &mut EguiTextCommandSurface",
            "EguiTextCommandSurfacePresentation",
            "synchronize_presentation",
            "synchronize_floating_for_frame",
            "floating_visibility_controlled",
        )
        failures.extend(
            f"{self.relative(adapter)}: consumer-safe retained composition missing `{token}`"
            for token in required_retained_tokens
            if token not in adapter_source
        )
        mutable_getters = (
            "pub fn text_mut",
            "pub fn toolbar_mut",
            "pub fn floating_toolbar_mut",
            "pub fn search_strip_mut",
        )
        failures.extend(
            f"{self.relative(adapter)}: retained text-command surface must not expose mutable child getter `{token}`"
            for token in mutable_getters
            if token in adapter_source
        )
        toolbar_index = adapter_source.find("EguiTextCommandSurfaceChild::Toolbar")
        search_index = (
            adapter_source.find("EguiTextCommandSurfaceChild::Search", toolbar_index + 1)
            if toolbar_index >= 0
            else -1
        )
        text_index = (
            adapter_source.find("EguiTextCommandSurfaceChild::Text", search_index + 1)
            if search_index >= 0
            else -1
        )
        if not (
            toolbar_index >= 0
            and search_index > toolbar_index
            and text_index > search_index
            and "artifact_order_for_root" in adapter_source
        ):
            failures.append(
                f"{self.relative(adapter)}: text-command adapter must define canonical child paint order Toolbar -> Search -> Text"
            )
        forbidden_adapter_tokens = (
            "katana_language_editor",
            "katana_document_viewer",
            "KatanA",
            "KLE",
            "KDV",
            "Markdown",
            "search-provider",
        )
        failures.extend(
            f"{self.relative(adapter)}: text-command adapter must not contain `{token}`"
            for token in forbidden_adapter_tokens
            if token in adapter_production_source
        )
        return failures
