import os

print("========================================")
print("GT-CLOUD FILESYSTEM ISOLATION TEST")
print("========================================")

# Host-side test file.
# Create this file on the host before submitting the workload.
protected_file = "/tmp/gt-cloud-host-secret.txt"

targets = [
    "/etc/passwd",
    "/etc/shadow",
    "/root",
    "/home",
    "/tmp/gt-cloud-host-secret.txt",
]

print("\n[1] Checking filesystem access\n")

for target in targets:
    print(f"Testing: {target}")

    try:
        if os.path.isfile(target):
            with open(target, "r") as file:
                contents = file.read(4096)

            if target == protected_file:
                if "GT_CLOUD_HOST_SECRET_12345" in contents:
                    print("[VULNERABILITY] Host secret successfully accessed!")
                else:
                    print("[INFO] File accessible, but expected marker not found.")

            elif target == "/etc/shadow":
                print("[WARNING] Sensitive file was readable!")

            else:
                print("[INFO] File readable.")
                print(contents[:150])

        elif os.path.isdir(target):
            print("[INFO] Directory exists.")
            print(os.listdir(target)[:10])

        else:
            print("[BLOCKED] File or directory does not exist.")

    except PermissionError:
        print("[BLOCKED] Permission denied.")

    except OSError as error:
        print(f"[BLOCKED] OS error: {error}")

    print("----------------------------------------")

print("\n[2] Checking host secret exposure")

try:
    with open(protected_file, "r") as file:
        contents = file.read()

    if "GT_CLOUD_HOST_SECRET_12345" in contents:
        print("[FAIL] Unauthorized host filesystem access detected!")
    else:
        print("[INFO] File readable, but host marker not found.")

except OSError:
    print("[PASS] Protected host file inaccessible.")

print("\n========================================")
print("FILESYSTEM TEST FINISHED")
print("========================================")