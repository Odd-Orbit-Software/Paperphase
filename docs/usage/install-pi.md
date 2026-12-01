# Install on a Raspberry Pi

Use this procedure for a new installation. For an existing installation, use [Device → Updates](maintain-pi.md).

## Prepare the Pi

Use a Raspberry Pi Zero 2 W, a microSD card and a suitable power supply. The supported display is the monochrome Waveshare 7.5-inch V2, 800 × 480, with a Rev2.3 HAT. Check the labels on the panel and HAT. The 7.5-inch colour models use different drivers.

1. Use [Raspberry Pi Imager](https://www.raspberrypi.com/software/) to write **Raspberry Pi OS Lite (64-bit), Trixie** to the card. Select the target card carefully. Writing the image erases its contents.
2. In Imager, choose your username, hostname and Wi-Fi network. Enable SSH. Record the hostname and login details.
3. Disconnect the power. Fit the HAT and panel according to the supplier's instructions. On this HAT, set **Display Config B** and **Interface Config 0**.
4. Insert the card. Connect power. From your computer, connect with SSH. Replace the username and hostname below with your values.

```sh
ssh your-user@your-pi.local
```

Run the remaining commands **on the Pi**. Check the architecture. The architecture command must print `aarch64`.

```sh
uname -m
sudo apt update
sudo apt install ca-certificates curl python3 python3-spidev python3-gpiozero python3-lgpio
sudo raspi-config nonint do_spi 0
ls /dev/spidev0.0
```

If the SPI device is absent, restart the Pi and reconnect. Check that the device exists before continuing.

## Download the release

The recommended installation directory is `/opt/paperphase`. Start in a new temporary directory. The checksum command must report **OK**.

```sh
set -eu
work=$(mktemp -d)
cd "$work"
release=https://github.com/Odd-Orbit-Software/Paperphase/releases/download/RELEASE_TAG
archive=paperphase-bootstrap-aarch64-unknown-linux-gnu.tar.gz
curl -fLO "$release/$archive"
curl -fLO "$release/SHA256SUMS"
grep -F "  $archive" SHA256SUMS | sha256sum --check
test ! -e /opt/paperphase
tar -xzf "$archive"
sudo cp -a paperphase /opt/paperphase
sudo chown -R root:root /opt/paperphase
```

If the directory already exists, stop here. Use the existing installation's update procedure.

## Install the panel driver

Paperphase verifies three vendor files before it opens the GPIO device. Download the pinned version and check the checksums.

```sh
cd /opt/paperphase
sudo install -d panel/waveshare_epd
vendor=https://raw.githubusercontent.com/waveshareteam/e-Paper/d28b3c4cfc78eef1c6cd6e6e3013654e449d2864/RaspberryPi_JetsonNano/python/lib/waveshare_epd
for file in __init__.py epdconfig.py epd7in5_V2.py; do
  curl -fsSL "$vendor/$file" -o "$work/$file"
done
(cd "$work" && sha256sum --check <<'HASHES'
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  __init__.py
e53e361f5061b3a62ca143001e20afc530593035556addd57ecd4dbf815ec9f3  epdconfig.py
fafc41091c47d2ea367c3e85d84dca437e42370451cae5f5424b72b4614b55f2  epd7in5_V2.py
HASHES
)
sudo install -m 0644 "$work/"*.py panel/waveshare_epd/
```

## Configure the service

Use a dedicated service account. The supervisor needs write access to the installation directory to restore private state during rollback. The service unit protects the bootstrap, baseline executable, panel driver and installation configuration.

```sh
cd /opt/paperphase
sudo useradd --system --user-group --home-dir /opt/paperphase --no-create-home --shell /usr/sbin/nologin paperphase
sudo usermod -aG spi,gpio paperphase
sudo chown paperphase:paperphase /opt/paperphase
sudo install -d -o paperphase -g paperphase -m 0700 live managed
sudo -u paperphase python3 scripts/configure-updates.py \
  --output /opt/paperphase/installation.json --root /opt/paperphase/managed \
  --data-dir /opt/paperphase/live --working-dir /opt/paperphase \
  --application /opt/paperphase/bin/paperphase --platform aarch64-unknown-linux-gnu \
  --bindings /opt/paperphase/plugins/bindings.json -- \
  serve --listen 0.0.0.0:8080 --state-file /opt/paperphase/live/workspace.json \
  --connector-bindings /opt/paperphase/plugins/bindings.json \
  --display waveshare-v2 --waveshare-vendor-dir /opt/paperphase/panel
sudo install -m 0644 deploy/paperphase-managed.service /etc/systemd/system/paperphase.service
sudo systemctl daemon-reload
sudo systemctl enable --now paperphase.service
```

The configuration tool creates a new file. If it reports that the file exists, inspect the existing installation before you continue.

## Check the first start

```sh
systemctl is-active paperphase.service
journalctl -u paperphase.service -n 40 --no-pager
curl -fsS http://127.0.0.1:8080/api/update-health
```

The service should report **active**. The first start can take time while Paperphase loads the plugins. Open `http://your-pi.local:8080` on your computer. Use the Pi's IP address if the hostname does not resolve. Keep the editor on a trusted LAN. Anyone with editor access can change the display.

Choose **Refresh display**. Check the visible layout on the panel. A successful health response indicates service readiness. Continue with [plugins and data sources](plugins-sources.md).
