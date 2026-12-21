#!/usr/bin/env bash
set -euo pipefail

# Builds a bootable Lubantino OS ISO from an official Ubuntu or Lubuntu ISO.
# Usage: sudo bash scripts/build-lubantino-iso.sh /path/to/ubuntu-or-lubuntu.iso

if [[ $# -lt 1 ]]; then
  echo "Usage: sudo bash $0 /path/to/ubuntu-or-lubuntu.iso"
  exit 1
fi
8
INPUT_ISO="$(realpath "$1")"
OUTPUT_ISO="$(pwd)/lubantino-os.iso"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
WORK_DIR="$(mktemp -d /tmp/lubantino-build.XXXXXX)"

if [[ $EUID -ne 0 ]]; then
  echo "Please run as root: sudo bash $0 $INPUT_ISO"
  exit 1
fi

cleanup() {
  umount "$WORK_DIR/edit/dev/pts" 2>/dev/null || true
  umount "$WORK_DIR/edit/dev" 2>/dev/null || true
  umount "$WORK_DIR/edit/proc" 2>/dev/null || true
  umount "$WORK_DIR/edit/sys" 2>/dev/null || true
  umount "$WORK_DIR/mnt" 2>/dev/null || true
  rm -rf "$WORK_DIR"
}
trap cleanup EXIT

echo "[1/5] Installing ISO remaster tools..."
apt-get update -y
apt-get install -y squashfs-tools xorriso rsync isolinux

echo "[2/5] Extracting source ISO..."
mkdir -p "$WORK_DIR/mnt" "$WORK_DIR/extract"
mount -o loop "$INPUT_ISO" "$WORK_DIR/mnt"
rsync --exclude=/casper/filesystem.squashfs -a "$WORK_DIR/mnt/" "$WORK_DIR/extract/"
unsquashfs -d "$WORK_DIR/edit" "$WORK_DIR/mnt/casper/filesystem.squashfs"

echo "[3/5] Applying Lubantino OS customizations inside chroot..."
cp -r "$ROOT_DIR" "$WORK_DIR/edit/tmp/lubantino-os-builder"
cp /etc/resolv.conf "$WORK_DIR/edit/etc/resolv.conf" || true
mount --bind /dev "$WORK_DIR/edit/dev"
mount --bind /dev/pts "$WORK_DIR/edit/dev/pts"
mount -t proc /proc "$WORK_DIR/edit/proc"
mount -t sysfs /sys "$WORK_DIR/edit/sys"

chroot "$WORK_DIR/edit" bash /tmp/lubantino-os-builder/scripts/customize-lubantino.sh
rm -rf "$WORK_DIR/edit/tmp/lubantino-os-builder"

umount "$WORK_DIR/edit/dev/pts" "$WORK_DIR/edit/dev" "$WORK_DIR/edit/proc" "$WORK_DIR/edit/sys"

echo "[4/5] Repacking SquashFS and updating ISO boot labels..."
rm -f "$WORK_DIR/extract/casper/filesystem.squashfs"
mksquashfs "$WORK_DIR/edit" "$WORK_DIR/extract/casper/filesystem.squashfs" -comp xz -b 1M

if [[ -f "$WORK_DIR/extract/boot/grub/grub.cfg" ]]; then
  sed -i 's/Try or Install Ubuntu/Try or Install Lubantino OS/g; s/Try or Install Lubuntu/Try or Install Lubantino OS/g; s/Ubuntu/Lubantino OS/g; s/Lubuntu/Lubantino OS/g' \
    "$WORK_DIR/extract/boot/grub/grub.cfg"
fi

echo "[5/5] Creating bootable ISO: $OUTPUT_ISO ..."
xorriso -as mkisofs \
  -r -V "Lubantino OS" \
  -o "$OUTPUT_ISO" \
  -J -l -cache-inodes \
  -isohybrid-mbr /usr/lib/ISOLINUX/isohdpfx.bin \
  -partition_offset 16 \
  -c boot.catalog \
  -b boot/grub/i386-pc/eltorito.img \
  -no-emul-boot -boot-load-size 4 -boot-info-table \
  "$WORK_DIR/extract"

echo "Success! Bootable ISO ready at: $OUTPUT_ISO"
