#!/usr/bin/env bash
set -e

git checkout main
git pull origin main

# Apply patch, or use git cherry-pick from a local branch
if git apply offline_mode.patch; then
    cd launcher
    cmd /c set PATH="%PATH%;C:\\Program Files (x86)\\Windows Kits\\10\\bin\\10.0.19041.0\\x64\\"
    cmd /c set HORIZON_LAUNCHER_VERSION=0.2.30
    cmd /c set HORIZON_LAUNCHER_TAG=launcher@0.2.30
    cargo build --release
    echo "Launcher updated and patched successfully."
else
    echo "Merge conflict: the upstream code around the entitlement gate changed."
    exit 1
fi