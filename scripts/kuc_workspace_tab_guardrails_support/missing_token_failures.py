from pathlib import Path
from guardrails.rust_source import read_module


class MissingTokenFailuresMethods:
    def missing_token_failures(
        self,
        path: Path,
        required: tuple[str, ...],
        message: str,
    ) -> list[str]:
        if not path.exists():
            return [f"{self.relative(path)}: {message}; source is missing"]
        source = self.read(path)
        return [
            f"{self.relative(path)}: {message}; missing token `{token}`"
            for token in required
            if token not in source
        ]

    def missing_token_failures_in_sources(
        self,
        paths: tuple[Path, ...],
        required: tuple[str, ...],
        message: str,
    ) -> list[str]:
        entrypoint, *helpers = paths
        if not entrypoint.exists():
            return [f"{self.relative(entrypoint)}: {message}; source is missing"]
        source = "\n".join(self.read(path) for path in (entrypoint, *helpers) if path.exists())
        return [
            f"{self.relative(entrypoint)}: {message}; missing token `{token}`"
            for token in required
            if token not in source
        ]

    def read(self, path: Path) -> str:
        return read_module(path)

    def relative(self, path: Path) -> str:
        return path.relative_to(self.root).as_posix()
