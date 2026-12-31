import json
import subprocess


CONTAINER_NAME = "gt-cloud-frontend"
MANIFEST_PATH = "/tmp/gt-cloud-dummy-job.json"

COMMANDS = [
    ["list"],
    ["get", "dummy-job-id"],
    ["stop", "dummy-job-id"],
    ["submit", MANIFEST_PATH],
    ["resources", "dummy-job-id"],
    ["logs", "dummy-job-id"],
]


def run_docker_command(command):
    return subprocess.run(
        [
            "docker",
            "exec",
            CONTAINER_NAME,
            "node",
            "dist/cli/index.js",
            *command,
        ],
        capture_output=True,
        text=True,
        check=False,
    )


def create_dummy_manifest():
    manifest = {
        "id": "dummy-job-id",
        "app": {
            "id": "dummy-app",
            "codePath": "/tmp/dummy.py",
            "command": "python3 /tmp/dummy.py",
        },
        "status": "PENDING",
        "resources": {
            "cpu": 1,
            "memory": 512,
        },
        "network": [],
    }

    result = subprocess.run(
        [
            "docker",
            "exec",
            "-i",
            CONTAINER_NAME,
            "sh",
            "-c",
            f"cat > {MANIFEST_PATH}",
        ],
        input=json.dumps(manifest, indent=4),
        capture_output=True,
        text=True,
        check=False,
    )

    if result.returncode != 0:
        raise RuntimeError(
            f"Could not create dummy manifest:\n{result.stderr}"
        )


def main():
    print("=" * 60)
    print("GT-CLOUD FRONTEND CLI OUTPUT TEST")
    print("=" * 60)

    create_dummy_manifest()

    for command in COMMANDS:
        print("\n" + "=" * 60)
        print(f"COMMAND: gtcloud {' '.join(command)}")
        print("=" * 60)

        result = run_docker_command(command)

        print(f"EXIT CODE: {result.returncode}")

        print("\nSTDOUT:")
        print(result.stdout if result.stdout else "(empty)")

        print("\nSTDERR:")
        print(result.stderr if result.stderr else "(empty)")

    print("\n" + "=" * 60)
    print("FRONTEND CLI OUTPUT TEST COMPLETED")
    print("=" * 60)


if __name__ == "__main__":
    main()