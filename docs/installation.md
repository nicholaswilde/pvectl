# Installation

`pvectl` is distributed as a prebuilt Rust binary via Homebrew, APT, Scoop, and GitHub Releases, or can be built from source with Cargo.

## :beer: Homebrew (macOS / Linux)

```bash
brew install nicholaswilde/homebrew-tap/pvectl
```

## :package: Debian / Ubuntu (APT)

```bash
curl -fsSL https://nicholaswilde.io/apt/KEY.gpg | sudo gpg --dearmor -o /usr/share/keyrings/nicholaswilde.gpg
echo "deb [signed-by=/usr/share/keyrings/nicholaswilde.gpg] https://nicholaswilde.io/apt ./" | sudo tee /etc/apt/sources.list.d/nicholaswilde.list
sudo apt-get update && sudo apt-get install pvectl
```

## :ice_cream: Scoop (Windows)

```powershell
scoop bucket add nicholaswilde https://github.com/nicholaswilde/scoop-bucket
scoop install pvectl
```

## :crab: From Source (Cargo)

```bash
git clone https://github.com/nicholaswilde/pvectl.git
cd pvectl
cargo build --release
```
