import subprocess
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
CLIENT_DIR = ROOT / "client"


def run_get_jobs():
    print(
        "\n========== INTEGRATION TEST: GET JOBS ==========\n",
        flush=True,
    )

    client_process = subprocess.run(
        ["npm", "start", "--", "list"],
        cwd=CLIENT_DIR,
        capture_output=True,
        text=True,
    )

    print("\n========== CLIENT OUTPUT ==========", flush=True)
    print(client_process.stdout, flush=True)

    if client_process.stderr:
        print(client_process.stderr, flush=True)

    if client_process.returncode != 0:
        raise RuntimeError(
            f"Get jobs client exited with code "
            f"{client_process.returncode}."
        )

    print("\n========== TEST RESULT ==========", flush=True)
    print("GET JOBS INTEGRATION TEST PASSED.", flush=True)


def main():
    try:
        run_get_jobs()

    except Exception as error:
        print(f"\nINTEGRATION TEST FAILED: {error}", flush=True)
        raise


if __name__ == "__main__":
    main()