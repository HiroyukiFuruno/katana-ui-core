import re


class ControlledPresentationChecks:
    def controlled_presentation_boundary_failures(self) -> list[str]:
        gutter_types_path = (
            self.root / "crates/katana-ui-core/src/text_surface/gutter_types.rs"
        )
        gutter_logic_path = self.root / "crates/katana-ui-core/src/text_surface/gutter.rs"
        props_path = self.root / "crates/katana-ui-core/src/text_surface/props.rs"
        controlled_path = self.root / "crates/katana-ui-core/src/text_surface/surface_controlled.rs"
        floating_path = (
            self.root
            / "crates/katana-ui-core/src/molecule/command_chrome/floating_model.rs"
        )
        paths = (
            gutter_types_path,
            gutter_logic_path,
            props_path,
            controlled_path,
            floating_path,
        )
        if not any(path.exists() for path in paths):
            return []

        failures: list[str] = []
        if gutter_types_path.exists():
            source = self.read(gutter_types_path)
            fields = self.public_struct_fields(
                source, "TextSurfaceAutomaticGutterPresentation"
            )
            forbidden = (
                "width",
                "display_label",
                "logical_row",
                "row_coordinate",
                "bounds",
                "coordinate",
                "panel_size",
                "UiRect",
                "TextSurfaceGutterRow",
            )
            failures.extend(
                f"{self.relative(gutter_types_path)}: controlled automatic gutter DTO must not accept `{token}`"
                for token in forbidden
                if (
                    bool(re.search(r"\bTextSurfaceGutterRow\b", fields))
                    if token == "TextSurfaceGutterRow"
                    else token in fields
                )
            )
            if "TextSurfaceGutterRowId" not in fields:
                failures.append(
                    f"{self.relative(gutter_types_path)}: controlled automatic gutter DTO must use KUC-issued row identities"
                )
            constructor_source = (
                self.read(gutter_logic_path) if gutter_logic_path.exists() else source
            )
            constructor = self.public_constructor_args(
                constructor_source, "TextSurfaceAutomaticGutterPresentation"
            )
            if constructor is None:
                failures.append(
                    f"{self.relative(gutter_types_path)}: controlled automatic gutter DTO must expose a zero-argument constructor"
                )
            elif constructor.strip():
                failures.append(
                    f"{self.relative(gutter_types_path)}: controlled automatic gutter constructor must not accept consumer geometry"
                )

        if props_path.exists():
            fields = self.public_struct_fields(
                self.read(props_path), "TextSurfacePresentation"
            )
            if not re.search(r"\bpub\s+automatic_gutter\s*:", fields):
                failures.append(
                    f"{self.relative(props_path)}: controlled TextSurface presentation must expose automatic_gutter"
                )
            if re.search(r"\bpub\s+gutter\s*:", fields):
                failures.append(
                    f"{self.relative(props_path)}: controlled TextSurface presentation must not expose legacy gutter props"
                )

        if controlled_path.exists():
            source = self.read(controlled_path)
            if "TextSurfaceGutter::from_controlled_automatic" not in source:
                failures.append(
                    f"{self.relative(controlled_path)}: controlled TextSurface synchronization must use KUC automatic gutter conversion"
                )
            if "TextSurfaceGutter::new(" in source:
                failures.append(
                    f"{self.relative(controlled_path)}: controlled TextSurface synchronization must not require consumer gutter geometry"
                )

        if floating_path.exists():
            source = self.read(floating_path)
            fields = self.public_struct_fields(source, "FloatingCommandToolbarPresentation")
            forbidden = ("panel_size", "width", "height", "bounds", "Size")
            failures.extend(
                f"{self.relative(floating_path)}: controlled floating toolbar DTO must not accept `{token}`"
                for token in forbidden
                if token in fields
            )
            constructor = self.public_constructor_args(
                source, "FloatingCommandToolbarPresentation"
            )
            if constructor is None:
                failures.append(
                    f"{self.relative(floating_path)}: controlled floating toolbar DTO must expose a presentation constructor"
                )
            elif any(token in constructor for token in forbidden):
                failures.append(
                    f"{self.relative(floating_path)}: controlled floating toolbar constructor must not accept panel dimensions"
                )

        measurement_path = (
            self.root
            / "crates/katana-ui-core/src/egui/text_surface/measurement.rs"
        )
        if measurement_path.exists():
            source = self.read(measurement_path)
            if "controlled_gutter_width" not in source:
                failures.append(
                    f"{self.relative(measurement_path)}: controlled gutter must be measured by KUC"
                )
            elif "rasterize_gutter_label" not in source:
                failures.append(
                    f"{self.relative(measurement_path)}: controlled gutter width must come from the KUC text raster"
                )
        return failures
