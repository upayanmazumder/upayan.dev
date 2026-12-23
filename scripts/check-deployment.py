#!/usr/bin/env python3
"""Validate encrypted secrets and render deployment manifests without a private key."""

from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

import yaml


ROOT = Path(__file__).resolve().parent.parent


def check_secrets() -> None:
    for path in (ROOT / "k8s").rglob("*.yaml"):
        for document in yaml.safe_load_all(path.read_text()):
            if not isinstance(document, dict) or document.get("kind") != "Secret":
                continue
            metadata = document.get("sops", {})
            if not metadata.get("age") or not metadata.get("mac", "").startswith("ENC["):
                raise ValueError(f"{path.name}: missing SOPS age metadata")
            for field in ("data", "stringData"):
                for value in document.get(field, {}).values():
                    if not isinstance(value, str) or not value.startswith("ENC["):
                        raise ValueError(f"{path.name}: unencrypted Secret value")


def render() -> str:
    with tempfile.TemporaryDirectory() as directory:
        tree = Path(directory) / "k8s"
        shutil.copytree(ROOT / "k8s", tree)
        app = tree / "apps/upayan-api"
        path = app / "kustomization.yaml"
        config = yaml.safe_load(path.read_text())
        # CI has no age key. Validate each referenced Secret before omitting the generator.
        for generator in config.pop("generators"):
            definition = yaml.safe_load((app / generator).read_text())
            if definition["kind"] != "ksops":
                raise ValueError("Unexpected deployment generator")
            for secret in definition["files"]:
                if not (app / secret).is_file():
                    raise ValueError("Missing encrypted Secret file")
        path.write_text(yaml.safe_dump(config))
        return subprocess.run(
            ["kubectl", "kustomize", str(app)],
            check=True,
            capture_output=True,
            text=True,
        ).stdout


if __name__ == "__main__":
    check_secrets()
    Path(sys.argv[1]).write_text(render())
    print("Deployment rendered. Secret values are SOPS-encrypted.")
