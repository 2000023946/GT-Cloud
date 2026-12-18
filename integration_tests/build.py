
import os
import signal
import socket
import subprocess
import time
import urllib.request
import urllib.error
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent

CLIENT_DIR = ROOT / "client"
DATA_PLANE_DIR = ROOT / "data-plane"
CONTROL_PLANE_DIR = ROOT / "control-plane" / "cmd" / "main"

CONTAINER_NAME = "gt-cloud-data-plane"
IMAGE_NAME = "my-app"

DATA_PLANE_PORT = 8000
CONTROL_PLANE_PORT = 8080

GO_STARTUP_ATTEMPTS = 3
DATA_PLANE_STARTUP_TIMEOUT = 180


def run_command(command, cwd):
    print(f"\nRunning: {' '.join(map(str, command))}", flush=True)

    subprocess.run(
        command,
        cwd=cwd,
        check=True,
    )


def cleanup_port(port):
    print(f"\n========== CHECK PORT {port} ==========", flush=True)

    result = subprocess.run(
        ["lsof", "-ti", f"TCP:{port}", "-sTCP:LISTEN"],
        capture_output=True,
        text=True,
        check=False,
    )

    pids = result.stdout.split()

    if not pids:
        print(f"Port {port} is available.", flush=True)
        return

    print(f"Port {port} is occupied. Force stopping listeners...", flush=True)

    for pid in pids:
        print(f"Killing PID {pid}...", flush=True)
        subprocess.run(["kill", "-9", pid], check=False)

    time.sleep(1)

    result = subprocess.run(
        ["lsof", "-ti", f"TCP:{port}", "-sTCP:LISTEN"],
        capture_output=True,
        text=True,
        check=False,
    )

    remaining = result.stdout.split()

    if remaining:
        raise RuntimeError(
            f"Could not free port {port}. Remaining PIDs: {remaining}"
        )

    print(f"Port {port} is now available.", flush=True)


def cleanup_docker():
    print("\n========== CLEANUP DOCKER ==========", flush=True)

    subprocess.run(
        ["docker", "rm", "-f", CONTAINER_NAME],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        check=False,
    )

    result = subprocess.run(
        [
            "docker",
            "ps",
            "-q",
            "--filter",
            f"publish={DATA_PLANE_PORT}",
        ],
        capture_output=True,
        text=True,
        check=False,
    )

    for container_id in result.stdout.split():
        print(
            f"Removing container using port {DATA_PLANE_PORT}: {container_id}",
            flush=True,
        )

        subprocess.run(
            ["docker", "rm", "-f", container_id],
            check=False,
        )

    print("Docker cleanup complete.", flush=True)


def pre_start_cleanup():
    print("\n========== PRE-START CLEANUP ==========", flush=True)

    cleanup_docker()
    cleanup_port(DATA_PLANE_PORT)
    cleanup_port(CONTROL_PLANE_PORT)


def build_client():
    print("\n========== BUILD CLIENT ==========", flush=True)

    run_command(
        ["npm", "run", "build"],
        CLIENT_DIR,
    )


def build_data_plane():
    print("\n========== BUILD DATA PLANE ==========", flush=True)

    run_command(
        [
            "docker",
            "build",
            "-f",
            "Dockerfile.run",
            "-t",
            IMAGE_NAME,
            ".",
        ],
        DATA_PLANE_DIR,
    )


def inspect_data_plane():
    print(
        "\n========== DATA PLANE CONTAINER STATUS ==========",
        flush=True,
    )

    subprocess.run(
        [
            "docker",
            "inspect",
            CONTAINER_NAME,
            "--format",
            "Status={{.State.Status}} ExitCode={{.State.ExitCode}} Error={{.State.Error}}",
        ],
        check=False,
    )

    print("\n========== DATA PLANE LOGS ==========", flush=True)

    subprocess.run(
        ["docker", "logs", CONTAINER_NAME],
        check=False,
    )


def start_data_plane():
    print("\n========== START DATA PLANE ==========", flush=True)

    command = [
        "docker",
        "run",
        "-d",
        "-i",
        "-t",
        "--rm",
        "--name",
        CONTAINER_NAME,
        "--privileged",
        "--cgroupns=host",
        "-v",
        "/sys/fs/cgroup:/sys/fs/cgroup:rw",
        "-p",
        f"{DATA_PLANE_PORT}:8080",
        IMAGE_NAME,
    ]

    run_command(command, ROOT)

    time.sleep(2)

    inspect_data_plane()

    result = subprocess.run(
        [
            "docker",
            "inspect",
            CONTAINER_NAME,
            "--format",
            "{{.State.Running}}",
        ],
        capture_output=True,
        text=True,
        check=False,
    )

    if result.stdout.strip() != "true":
        raise RuntimeError("Rust data plane exited during startup.")

    print("Rust data-plane container is running.", flush=True)


def wait_for_data_plane(timeout=DATA_PLANE_STARTUP_TIMEOUT):
    print(
        "\n========== WAIT FOR RUST HTTP SERVER ==========",
        flush=True,
    )

    deadline = time.time() + timeout

    while time.time() < deadline:

        # Check that the container itself is still running.
        result = subprocess.run(
            [
                "docker",
                "inspect",
                CONTAINER_NAME,
                "--format",
                "{{.State.Running}}",
            ],
            capture_output=True,
            text=True,
            check=False,
        )

        if result.stdout.strip() != "true":
            inspect_data_plane()
            raise RuntimeError("Rust data-plane container exited.")

        try:
            request = urllib.request.Request(
                f"http://localhost:{DATA_PLANE_PORT}/",
                method="GET",
            )

            try:
                with urllib.request.urlopen(request, timeout=3) as response:
                    print(
                        f"Rust HTTP server is ready. Status: {response.status}",
                        flush=True,
                    )
                    return

            except urllib.error.HTTPError as error:
                # 404 or 405 still proves the HTTP server is responding.
                print(
                    f"Rust HTTP server is responding. Status: {error.code}",
                    flush=True,
                )
                return

        except Exception:
            print(
                "Rust HTTP server is not ready yet...",
                flush=True,
            )
            time.sleep(2)

    print("\nRust data-plane startup timed out.", flush=True)
    inspect_data_plane()

    raise TimeoutError(
        f"Rust HTTP server did not respond within {timeout} seconds."
    )


def start_control_plane():
    print("\n========== START CONTROL PLANE ==========", flush=True)

    env = os.environ.copy()
    env["DATA_PLANE_URL"] = f"http://localhost:{DATA_PLANE_PORT}"

    return subprocess.Popen(
        ["go", "run", "."],
        cwd=CONTROL_PLANE_DIR,
        env=env,
        start_new_session=True,
    )


def stop_control_plane(process):
    if process is None or process.poll() is not None:
        return

    print("\nStopping Go control plane...", flush=True)

    try:
        os.killpg(process.pid, signal.SIGTERM)
        process.wait(timeout=5)

    except subprocess.TimeoutExpired:
        print("Force stopping Go control plane...", flush=True)

        try:
            os.killpg(process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass

        process.wait()

    except ProcessLookupError:
        pass


def wait_for_port(port, process=None, timeout=60):
    print(f"\nWaiting for port {port}...", flush=True)

    deadline = time.time() + timeout

    while time.time() < deadline:

        if process is not None and process.poll() is not None:
            raise RuntimeError(
                f"Process exited with code {process.returncode} "
                f"before port {port} became available."
            )

        try:
            with socket.create_connection(
                ("localhost", port),
                timeout=1,
            ):
                print(f"Port {port} is ready.", flush=True)
                return

        except OSError:
            time.sleep(1)

    raise TimeoutError(f"Port {port} did not become ready.")


def start_control_plane_with_retry():
    for attempt in range(1, GO_STARTUP_ATTEMPTS + 1):

        print(
            f"\n========== GO STARTUP ATTEMPT "
            f"{attempt}/{GO_STARTUP_ATTEMPTS} ==========",
            flush=True,
        )

        process = None

        try:
            cleanup_port(CONTROL_PLANE_PORT)

            process = start_control_plane()

            wait_for_port(
                CONTROL_PLANE_PORT,
                process,
                timeout=30,
            )

            print("Go control plane started successfully.", flush=True)
            return process

        except Exception as error:
            print(
                f"\nGo startup attempt {attempt} failed: {error}",
                flush=True,
            )

            stop_control_plane(process)
            cleanup_port(CONTROL_PLANE_PORT)

            if attempt == GO_STARTUP_ATTEMPTS:
                raise RuntimeError(
                    f"Go control plane failed after "
                    f"{GO_STARTUP_ATTEMPTS} attempts."
                ) from error

            print("Retrying Go control plane...", flush=True)
            time.sleep(2)

    raise RuntimeError("Go control plane could not be started.")


def stop_data_plane():
    print(
        "\n========== FINAL DATA PLANE DIAGNOSTICS ==========",
        flush=True,
    )

    inspect_data_plane()

    print("\nStopping Rust data plane...", flush=True)

    subprocess.run(
        ["docker", "rm", "-f", CONTAINER_NAME],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        check=False,
    )


def main():
    control_plane_process = None

    try:
        pre_start_cleanup()

        build_client()
        build_data_plane()

        cleanup_port(DATA_PLANE_PORT)
        cleanup_port(CONTROL_PLANE_PORT)

        start_data_plane()

        # Wait for Axum to respond over HTTP, not just accept TCP.
        wait_for_data_plane()

        # Only start Go after Rust HTTP is responding.
        control_plane_process = start_control_plane_with_retry()

        print("\n========== GT-CLOUD IS RUNNING ==========", flush=True)
        print("Client: Built", flush=True)
        print(f"Rust Data Plane: localhost:{DATA_PLANE_PORT}", flush=True)
        print(f"Go Control Plane: localhost:{CONTROL_PLANE_PORT}", flush=True)

        print(
            "\nRun your npm submission command in another terminal.",
            flush=True,
        )
        print("Press Ctrl+C here when finished.", flush=True)

        while True:
            if control_plane_process.poll() is not None:
                raise RuntimeError(
                    "Go control plane exited unexpectedly."
                )

            time.sleep(1)

    except KeyboardInterrupt:
        print("\n\nShutting down GT-Cloud...", flush=True)

    except Exception as error:
        print(f"\nBUILD FAILED: {error}", flush=True)
        raise

    finally:
        stop_control_plane(control_plane_process)
        stop_data_plane()

        print("\nGT-Cloud services stopped.", flush=True)
        print("Docker container removed.", flush=True)
        print("Ports 8000 and 8080 should be released.", flush=True)


if __name__ == "__main__":
    main()
