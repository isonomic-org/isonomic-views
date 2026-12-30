#!/usr/bin/env bash
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later
# Unpack only into this job's temporary directory. No machine-wide driver install.
set -euo pipefail
cd "$1"

fetch() {
  curl --fail --silent --show-error --location --retry 3 --output "$1" "$2"
  echo "$3  $1" | sha256sum --check -
}

fetch loader.zip \
  https://sdk.lunarg.com/sdk/download/1.4.370.0/windows/VulkanRT-X64-1.4.370.0-Components.zip \
  c6da9e9a9cd77302e93fa4d1c5e1bbe7587abad80108d5dbebebe0d9ee9dd82f
7z e -y loader.zip 'VulkanRT-X64-1.4.370.0-Components/x64/vulkan-1.dll'

fetch mesa.7z \
  https://github.com/pal1000/mesa-dist-win/releases/download/26.3.3/mesa3d-26.3.3-release-msvc.7z \
  13e1eac06eae95235d9fc539479e76249aae620073db2a9f3724c25a4d92f48c
7z x -y mesa.7z 'x64/vulkan_lvp.dll' 'x64/lvp_icd.x86_64.json'

fetch encoder.tgz \
  https://registry.npmjs.org/@ffmpeg-installer/win32-x64/-/win32-x64-4.1.0.tgz \
  2aa313be3585994d710197bc4196f5fcbb6a1469be1013b24d200e45d773592f
tar -xzf encoder.tgz --strip-components=1 package/ffmpeg.exe
