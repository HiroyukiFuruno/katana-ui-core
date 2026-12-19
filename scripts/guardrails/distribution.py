import tomllib


class DistributionChecks:
    def single_crate_distribution_failures(self) -> list[str]:
        """Keep all public KUC capabilities in the katana-ui-core package."""
        core_root = self.root / "crates/katana-ui-core"
        manifest_path = core_root / "Cargo.toml"
        lib_path = core_root / "src/lib.rs"
        if not manifest_path.exists() and not lib_path.exists():
            return []

        failures: list[str] = []
        retired_crates = (
            "katana-ui-core-text-raster",
            "katana-ui-core-svg-raster",
            "katana-ui-core-egui-adapter",
        )
        for crate in retired_crates:
            manifest = self.root / "crates" / crate / "Cargo.toml"
            if manifest.exists():
                failures.append(
                    f"{self.relative(manifest)}: retired capability must remain inside katana-ui-core"
                )

        if not manifest_path.exists():
            return [
                *failures,
                "crates/katana-ui-core/Cargo.toml: single public package manifest is missing",
            ]
        manifest = tomllib.loads(self.read(manifest_path))
        features = manifest.get("features", {})
        if features.get("default") != []:
            failures.append(
                "crates/katana-ui-core/Cargo.toml: default features must remain empty"
            )
        for feature in ("text-raster", "svg-raster"):
            if feature not in features:
                failures.append(
                    f"crates/katana-ui-core/Cargo.toml: missing public `{feature}` feature"
                )
        egui_features = features.get("egui")
        if not isinstance(egui_features, list) or not {
            "text-raster",
            "svg-raster",
        }.issubset(egui_features):
            failures.append(
                "crates/katana-ui-core/Cargo.toml: `egui` must enable text-raster and svg-raster"
            )

        if not lib_path.exists():
            return [
                *failures,
                "crates/katana-ui-core/src/lib.rs: public module entrypoint is missing",
            ]
        lib_source = self.read(lib_path)
        required_modules = (
            ('#[cfg(feature = "egui")]\npub mod egui;', "egui"),
            ('#[cfg(feature = "text-raster")]\npub mod text_raster;', "text_raster"),
            ('#[cfg(feature = "svg-raster")]\npub mod svg_raster;', "svg_raster"),
        )
        for declaration, module in required_modules:
            if declaration not in lib_source:
                failures.append(
                    f"crates/katana-ui-core/src/lib.rs: missing feature-gated public `{module}` module"
                )
            module_path = core_root / "src" / module
            if not module_path.exists():
                failures.append(
                    f"{self.relative(module_path)}: public `{module}` module path is missing"
                )

        egui_tests = tuple((core_root / "tests").glob("egui_*.rs"))
        if not egui_tests:
            failures.append(
                "crates/katana-ui-core/tests: moved egui integration contracts are missing"
            )
        for test_path in egui_tests:
            if not self.read(test_path).startswith('#![cfg(feature = "egui")]\n'):
                failures.append(
                    f"{self.relative(test_path)}: egui integration contract must be feature-gated"
                )
        return failures
