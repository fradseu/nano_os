#!/usr/bin/env bash
set -e

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT_DIR"

cargo build --manifest-path kernel/Cargo.toml

rm -rf iso_root
mkdir -p iso_root/boot
cp kernel/target/x86_64-unknown-none/debug/kernel iso_root/boot/kernel
cp limine/limine-bios.sys limine/limine-bios-cd.bin limine/limine-uefi-cd.bin limine.conf iso_root/boot/

xorriso -as mkisofs -b boot/limine-bios-cd.bin \
    -no-emul-boot -boot-load-size 4 -boot-info-table \
    --efi-boot boot/limine-uefi-cd.bin \
    -efi-boot-part --efi-boot-image --protective-msdos-label \
    iso_root -o nano_os.iso

./limine/limine bios-install nano_os.iso

# RAIOX=1 ./run.sh grava em qemu-int.log cada interrupcao e excecao que a CPU
# dispara (o "raio-X" das aulas). Deixa o boot um pouco mais lento.
EXTRA=()
if [ "${RAIOX:-0}" = "1" ]; then
    EXTRA+=(-d int,cpu_reset -D qemu-int.log)
fi

# O que vier depois de ./run.sh vai direto para o QEMU (o nano_os_start.run usa isso).
# -no-reboot: num triple fault o QEMU para, em vez de reiniciar em loop e
# esconder o erro.
qemu-system-x86_64 -cdrom nano_os.iso -serial stdio -display none -no-reboot "${EXTRA[@]}" "$@"
