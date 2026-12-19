import re
from .rust_source import read_module
from pathlib import Path


class SourceChecks:
    def with_snapshot(self, operation):
        # 複数の規則が同じモジュールを調べる間だけ共有し、次の実行には持ち越さない。
        self._sources = {}
        try:
            return operation()
        finally:
            self._sources = None

    def rust_files(self, base: Path) -> list[Path]:
        if not base.exists():
            return []
        return sorted(base.rglob("*.rs"))

    def relative(self, path: Path) -> str:
        return path.relative_to(self.root).as_posix()

    def read(self, path: Path) -> str:
        sources = getattr(self, "_sources", None)
        if sources is None:
            return read_module(path)
        if path not in sources:
            sources[path] = read_module(path)
        return sources[path]

    def read_rust_dir(self, path: Path) -> str:
        return "\n".join(self.read(source) for source in self.rust_files(path))

    def production_source(self, source: str) -> str:
        marker = "\n#[cfg(test)]\nmod tests"
        if marker in source:
            return source.split(marker, maxsplit=1)[0]
        return source

    def public_struct_fields(self, source: str, name: str) -> str:
        match = re.search(
            rf"pub\s+struct\s+{re.escape(name)}\s*\{{(?P<fields>[^}}]*)\}}",
            source,
            re.DOTALL,
        )
        return match.group("fields") if match else ""

    def public_constructor_args(self, source: str, name: str) -> str | None:
        match = re.search(
            rf"impl\s+{re.escape(name)}\s*\{{.*?pub\s+(?:const\s+)?fn\s+new\s*\((?P<args>[^)]*)\)",
            source,
            re.DOTALL,
        )
        return match.group("args") if match else None

    def generic_contract_docs_source(self) -> str:
        paths = (
            self.root
            / "openspec/changes/establish-kuc-atoms-molecules-catalog/quality-gates-contract.md",
            self.root
            / "openspec/changes/establish-kuc-atoms-molecules-catalog/storybook-catalog-contract.md",
            self.root
            / "openspec/changes/establish-kuc-atoms-molecules-catalog/specs/kuc-quality-gates/spec.md",
            self.root
            / "openspec/changes/establish-kuc-atoms-molecules-catalog/specs/kuc-storybook-catalog/spec.md",
        )
        return "\n".join(self.read(path) for path in paths if path.exists())

    def guard_docs_source(self) -> str:
        paths = (
            self.root / "docs/architecture/ui-separation/ui-core-parity-gap.md",
            self.root / "docs/architecture/ui-separation/owned-ui-task-map.md",
        )
        return "\n".join(self.read(path) for path in paths if path.exists())
