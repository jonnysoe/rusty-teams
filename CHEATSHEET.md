# Cheatsheet
## Installation
Debian/Ubuntu
```
sudo apt install -y mold libglib2.0-dev libfontconfig-dev libasound2-dev libpulse-dev libva-dev libxkbcommon-dev libxkbcommon-x11-dev libx11-dev libxcb1-dev libxext-dev libxfixes-dev libxdamage-dev libxrandr-dev libxcomposite-dev libwayland-dev libpipewire-0.3-dev
```
Clang should be installed separately
```
wget -q0- https://apt.llvm.org/llvm.sh | sudo bash -s -- 22 all
sudo ln -s /usr/bin/clang /usr/bin/clang-22
sudo ln -s /usr/bin/clang++ /usr/bin/clang++-22
sudo ln -s /usr/bin/clang-tidy /usr/bin/clang-tidy-22
sudo ln -s /usr/bin/clang-format /usr/bin/clang-format-22
sudo ln -s /usr/bin/git-clang-format /usr/bin/git-clang-format-22
```

## Quick start
Test without login
```
cargo run -p app -- --demo
```

Run program directory without login
```
./target/debug/teams --demo
```