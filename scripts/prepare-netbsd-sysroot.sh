#!/usr/bin/env bash
#
# Prepare the sysroot of NetBSD for the cross build.
#
# WHAT: this script downloads the base set of NetBSD and extracts the library
#       "libexecinfo" into the directory that it is given.
# WHY:  the container of the cross build for NetBSD carries the *linker
#       symlink* of the library "libexecinfo" in its sysroot, but not the
#       library that the symlink points to. The symlink points at
#       "libexecinfo.so.0.0", and that file was not copied into the image.
#       The standard library of Rust uses the functions of "libexecinfo" for
#       the backtrace, and the shared object that the C library of
#       "sevenz-rust2" builds is linked against it. The linker therefore
#       asks for "-lexecinfo", finds the dangling symlink and refuses the
#       link:
#
#         ld: cannot find -lexecinfo
#
#       The library itself is part of the base set of NetBSD, and the script
#       takes it from there. The build then links against the real library
#       of NetBSD — and the program needs that library at run time on a real
#       NetBSD machine, where it is part of the system.
#
# EXAMPLE:
#     ./scripts/prepare-netbsd-sysroot.sh "$RUNNER_TEMP/netbsd-lib"
#
# The script changes nothing in the repository. It writes only into the
# directory that it is given.

set -euo pipefail

# The version of NetBSD whose base set is used.
#
# WHY: the sysroot of the container was built from this version, and the
#       library of another version would not match it.
NETBSD_VERSION="10.0"

# The place where the sets of NetBSD are archived.
NETBSD_ARCHIVE="https://archive.netbsd.org/pub/NetBSD-archive"

# The three entries of the library.
#
# WHY: the symlink for the linker, the symlink of the library and the
#       library itself. A symlink without the file it points to is of no
#       use to the linker.
DATEIEN="libexecinfo.so libexecinfo.so.0 libexecinfo.so.0.0"

target="${1:-}"
if [ -z "$target" ]; then
    echo "usage: $0 <directory>" >&2
    exit 2
fi

mkdir -p "$target"

# WHY: the library is fetched once. The runner of the pipeline starts with
#       an empty temporary directory, and the script is called once per run.
if [ -e "$target/libexecinfo.so.0.0" ]; then
    echo "the library of NetBSD is already there: $target"
    exit 0
fi

archive="$(mktemp "${TMPDIR:-/tmp}/phaircommander-netbsd-XXXXXX.tar.xz")"
trap 'rm -f "$archive"' EXIT

url="${NETBSD_ARCHIVE}/NetBSD-${NETBSD_VERSION}/amd64/binary/sets/base.tar.xz"
echo "the base set of NetBSD is fetched: $url"
curl --fail --silent --show-error --location "$url" --output "$archive"

# WHY: the three components ".", "usr" and "lib" are cut off, so that the
#       library lies directly in the directory that the linker is told.
tar -xJf "$archive" -C "$target" --strip-components=3 --wildcards './usr/lib/libexecinfo.so*'

for datei in $DATEIEN; do
    if [ ! -e "$target/$datei" ]; then
        echo "FEHLER: $datei fehlt in $target" >&2
        exit 1
    fi
done

echo "the library of NetBSD lies in $target"
