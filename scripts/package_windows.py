"""Monta o portable com executáveis compilados e dependências upstream fixadas."""
import argparse
import hashlib
from pathlib import Path
import tempfile
import urllib.request
from zipfile import ZipFile, ZIP_DEFLATED
import struct

ROOT = Path(__file__).resolve().parents[1]
ASSETS = {
    "otd.zip": ("https://github.com/OpenTabletDriver/OpenTabletDriver/releases/download/v0.6.7/OpenTabletDriver-0.6.7_win-x64.zip", "4ee9ae149404f0b39132624e488507639c8ce56d1ec77755c66ee7e58562110a"),
    "OpenTabletDriver-0.6.7-src.tar.gz": ("https://codeload.github.com/OpenTabletDriver/OpenTabletDriver/tar.gz/refs/tags/v0.6.7", "95e8fe646ccfcee97da5477f2432ce3265ec6c0c5356a23b1b2f41a0b738796f"),
    "net.zip": ("https://builds.dotnet.microsoft.com/dotnet/Runtime/8.0.34/dotnet-runtime-8.0.34-win-x64.zip", "7c605e2a187cb315d90b6b595358260443df863040d6c95597f8d8a2f2061786"),
    "ViGEmBus_1.22.0_x64_x86_arm64.exe": ("https://github.com/nefarius/ViGEmBus/releases/download/v1.22.0/ViGEmBus_1.22.0_x64_x86_arm64.exe", "89220a7865076b342892f98865f3499fb7c4cfd673159e89d352c360fd014c6a"),
}


def checked_asset(cache, name):
    url, expected = ASSETS[name]
    item = cache / name
    if not item.is_file():
        with urllib.request.urlopen(url, timeout=120) as response:
            data = response.read()
        if hashlib.sha256(data).hexdigest() != expected:
            raise ValueError(f"SHA-256 divergente em {name}")
        item.write_bytes(data)
    elif hashlib.sha256(item.read_bytes()).hexdigest() != expected:
        raise ValueError(f"Arquivo em cache diverge do hash em {name}")
    return item


def verify_icon(exe):
    icon = (ROOT / "apps/desktop/icons/icon.ico").read_bytes()
    data = exe.read_bytes()
    count, = struct.unpack_from("<H", icon, 4)
    for index in range(count):
        length, offset = struct.unpack_from("<II", icon, 14 + 16 * index)
        if icon[offset:offset + length] not in data:
            raise ValueError(f"Compile novamente {exe.name} com o ícone atual")


def package(build, path, cache):
    cache.mkdir(parents=True, exist_ok=True)
    assets = {name: checked_asset(cache, name) for name in ASSETS}
    tmp = path.with_suffix(".tmp.zip")
    try:
        with ZipFile(tmp, "w", ZIP_DEFLATED, compresslevel=6) as output:
            for name in ["onboardcore-daemon.exe", "onboardcore-ui.exe"]:
                verify_icon(build / name)
                output.write(build / name, name)
            loader = build / "WebView2Loader.dll"
            if loader.is_file():
                output.write(loader, loader.name)
            for name in ["README.md", "ARCHITECTURE.md"]:
                output.write(ROOT / name, name)
            for license_file in (ROOT / "third-party").glob("*.txt"):
                output.write(license_file, "Extras/Licencas/" + license_file.name)
            with ZipFile(assets["otd.zip"]) as driver:
                for name in ["OpenTabletDriver.Daemon.exe", "OpenTabletDriver.Console.exe"]:
                    entry = next(i for i in driver.namelist() if i.endswith("/" + name))
                    output.writestr("Extras/Tablet/" + name, driver.read(entry))
            with ZipFile(assets["net.zip"]) as runtime:
                for item in runtime.infolist():
                    if not item.is_dir():
                        output.writestr("Extras/Tablet/dotnet/" + item.filename, runtime.read(item))
            output.write(assets["OpenTabletDriver-0.6.7-src.tar.gz"], "Extras/Licencas/OpenTabletDriver-0.6.7-src.tar.gz")
            output.write(assets["ViGEmBus_1.22.0_x64_x86_arm64.exe"], "Extras/ViGEmBus_1.22.0.exe")
        with ZipFile(tmp) as output:
            if output.testzip() is not None:
                raise ValueError("Falha de integridade no portable")
        tmp.replace(path)
    finally:
        tmp.unlink(missing_ok=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("build", type=Path)
    parser.add_argument("zip", type=Path)
    parser.add_argument("--cache", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as scratch:
        package(args.build, args.zip, args.cache or Path(scratch))
