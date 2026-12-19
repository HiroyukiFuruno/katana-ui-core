

class ChoiceChecks:
    def choice_api_boundary_failures(self) -> list[str]:
        choice = self.root / "crates/katana-ui-core/src/molecule/selection/choice.rs"
        accessors = self.root / "crates/katana-ui-core/src/molecule/selection/accessors.rs"
        options = self.root / "crates/katana-ui-core/src/molecule/selection/options.rs"
        failures: list[str] = []
        if choice.exists():
            source = self.read(choice)
            macro_body = source.split("choice_molecule!(SelectBox", maxsplit=1)[0]
            combo_only_builders = (
                "pub fn input_value",
                "pub fn filter_result",
                "pub fn free_input",
            )
            failures.extend(
                f"{self.relative(choice)}: combo-only builder `{token}` must not be inside choice_molecule macro"
                for token in combo_only_builders
                if token in macro_body
            )
            combo_impl = source.split("impl ComboBox", maxsplit=1)[-1]
            failures.extend(
                f"{self.relative(choice)}: ComboBox is missing combo-only builder `{token}`"
                for token in combo_only_builders
                if token not in combo_impl
            )
            breadcrumb_only_builders = ("pub fn crumb_action",)
            failures.extend(
                f"{self.relative(choice)}: breadcrumb-only builder `{token}` must not be inside choice_molecule macro"
                for token in breadcrumb_only_builders
                if token in macro_body
            )
            breadcrumb_impl = source.split("impl Breadcrumb", maxsplit=1)[-1]
            failures.extend(
                f"{self.relative(choice)}: Breadcrumb is missing breadcrumb-only builder `{token}`"
                for token in breadcrumb_only_builders
                if token not in breadcrumb_impl
            )
        if options.exists():
            source = self.read(options)
            macro_body = source.split("selection_options!(Breadcrumb)", maxsplit=1)[0]
            specialized_builders = (
                ("Tabs", "tabs-only builder", "pub fn icon_action"),
                ("SideMenu", "side-menu-only builder", "pub fn hover_expansion"),
                ("SelectionList", "selection-list-only builder", "pub fn section"),
                ("SelectionList", "selection-list-only builder", "pub fn marker"),
                ("SelectionList", "selection-list-only builder", "pub fn more_row"),
            )
            failures.extend(
                f"{self.relative(options)}: {label} `{token}` must not be inside selection_options macro"
                for _, label, token in specialized_builders
                if token in macro_body
            )
            for target, label, token in specialized_builders:
                target_impl = source.split(f"impl {target}", maxsplit=1)[-1]
                if token not in target_impl:
                    failures.append(
                        f"{self.relative(options)}: {target} is missing {label} `{token}`"
                    )
        if accessors.exists():
            source = self.read(accessors)
            macro_body = source.split("selection_accessors!(Breadcrumb)", maxsplit=1)[0]
            combo_only_accessors = (
                "pub fn input_model",
                "pub fn filter_results",
                "pub fn allows_free_input",
            )
            failures.extend(
                f"{self.relative(accessors)}: combo-only accessor `{token}` must not be inside selection_accessors macro"
                for token in combo_only_accessors
                if token in macro_body
            )
            combo_impl = source.split("impl ComboBox", maxsplit=1)[-1]
            failures.extend(
                f"{self.relative(accessors)}: ComboBox is missing combo-only accessor `{token}`"
                for token in combo_only_accessors
                if token not in combo_impl
            )
            specialized_accessors = (
                ("Breadcrumb", "breadcrumb-only accessor", "pub fn crumb_action_model"),
                ("Tabs", "tabs-only accessor", "pub fn icon_action_model"),
                ("SideMenu", "side-menu-only accessor", "pub fn hover_expansion_model"),
                ("SelectionList", "selection-list-only accessor", "pub fn section_model"),
                ("SelectionList", "selection-list-only accessor", "pub fn marker_model"),
                ("SelectionList", "selection-list-only accessor", "pub fn has_more_row"),
            )
            failures.extend(
                f"{self.relative(accessors)}: {label} `{token}` must not be inside selection_accessors macro"
                for _, label, token in specialized_accessors
                if token in macro_body
            )
            for target, label, token in specialized_accessors:
                target_impl = source.split(f"impl {target}", maxsplit=1)[-1]
                if token not in target_impl:
                    failures.append(
                        f"{self.relative(accessors)}: {target} is missing {label} `{token}`"
                    )
        return failures
