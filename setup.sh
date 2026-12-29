#!/bin/sh
# Issue a random access key. Store only its digest in the server configuration.
set -eu
umask 077
name=${1:-owner}
role=${2:-editor}
case "$name" in ''|*[!a-zA-Z0-9_-]*) echo 'Invalid account name' >&2; exit 1;; esac
case "$role" in editor|viewer) ;; *) echo 'Expected editor or viewer' >&2; exit 1;; esac
if [ -f access.conf ] && grep -q "^$name " access.conf; then
  echo 'Account already exists. Remove its line before issuing a replacement.' >&2
  exit 1
fi
key=$(openssl rand -hex 32)
digest=$(printf '%s' "$key" | openssl dgst -sha256 -r)
printf '%s %s %s\n' "$name" "$role" "${digest%% *}" >> access.conf
chmod 644 access.conf
printf '%s\n' "$key"
