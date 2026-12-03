#!/usr/bin/env python3
"""Expose an SSH-forwarded Unix socket on a loopback-only TCP endpoint."""

import argparse
import os
import signal
import socket
import stat
import threading
from pathlib import Path
from typing import Optional


BUFFER_SIZE = 64 * 1024
LISTEN_HOST = '127.0.0.1'


def validate_unix_socket(path: Path) -> None:
    """Require the root-owned single-link socket created by the SSH daemon."""
    info = path.lstat()
    if not stat.S_ISSOCK(info.st_mode):
        raise RuntimeError('upstream path is not a Unix socket')
    if path.is_symlink() or info.st_uid != os.geteuid():
        raise RuntimeError('upstream socket ownership is invalid')
    if stat.S_IMODE(info.st_mode) != 0o600 or info.st_nlink != 1:
        raise RuntimeError('upstream socket metadata is invalid')


def pump(source: socket.socket, target: socket.socket) -> None:
    """Copy one direction and preserve HTTP streaming through a half-close."""
    try:
        while True:
            chunk = source.recv(BUFFER_SIZE)
            if not chunk:
                break
            target.sendall(chunk)
    except OSError:
        pass
    finally:
        try:
            target.shutdown(socket.SHUT_WR)
        except OSError:
            pass


def handle_client(client: socket.socket, unix_socket: Path) -> None:
    """Connect one accepted TCP stream to the protected Unix socket."""
    upstream = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    try:
        upstream.connect(str(unix_socket))
        forward = threading.Thread(target=pump, args=(client, upstream), daemon=True)
        reverse = threading.Thread(target=pump, args=(upstream, client), daemon=True)
        forward.start()
        reverse.start()
        forward.join()
        reverse.join()
    finally:
        upstream.close()
        client.close()


def serve(port: int, unix_socket: Path) -> None:
    """Serve until SIGTERM or SIGINT without accepting non-loopback traffic."""
    validate_unix_socket(unix_socket)
    stopping = threading.Event()
    listener: Optional[socket.socket] = socket.socket(
        socket.AF_INET, socket.SOCK_STREAM
    )
    listener.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    listener.bind((LISTEN_HOST, port))
    listener.listen(128)
    listener.settimeout(0.5)

    def stop(_signum: int, _frame: object) -> None:
        stopping.set()

    signal.signal(signal.SIGTERM, stop)
    signal.signal(signal.SIGINT, stop)
    try:
        while not stopping.is_set():
            try:
                client, _address = listener.accept()
            except socket.timeout:
                continue
            thread = threading.Thread(
                target=handle_client,
                args=(client, unix_socket),
                daemon=True,
            )
            thread.start()
    finally:
        listener.close()


def main() -> None:
    """Parse the fixed loopback port and protected Unix socket identity."""
    parser = argparse.ArgumentParser()
    parser.add_argument('--listen-port', required=True, type=int)
    parser.add_argument('--unix-socket', required=True, type=Path)
    arguments = parser.parse_args()
    if not 1 <= arguments.listen_port <= 65535:
        parser.error('--listen-port must be between 1 and 65535')
    serve(arguments.listen_port, arguments.unix_socket)


if __name__ == '__main__':
    main()
