import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile


def read(path):
    out = subprocess.run(["opa", "eval", "--format", "json", "-i", str(path), "input"], capture_output=True, text=True)
    if out.returncode != 0:
        raise SystemExit(out.stdout + out.stderr)
    return json.loads(out.stdout)["result"][0]["expressions"][0]["value"]


def main():
    examples = read(pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "site/data/examples.yaml"))
    shown = read(pathlib.Path(sys.argv[2] if len(sys.argv) > 2 else "site/data/tests_example.yaml"))
    ergo_rego = pathlib.Path(sys.argv[3] if len(sys.argv) > 3 else "dist/ergo.rego")
    ergo_bin = os.environ.get("ERGO_BIN")
    if not ergo_bin:
        raise SystemExit("Set ERGO_BIN to the ergo command")
    spec = re.search(r'^_spec := "(v[^"]+)"$', ergo_rego.read_text(), re.M).group(1)
    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        (tmp / "policy.yaml").write_text(f"ergo_spec: {spec}\n{examples['deploy']['policy']}\n\n{shown['tests']}\n")
        (tmp / "ergo.rego").write_text(ergo_rego.read_text())
        run = subprocess.run([ergo_bin, "test", "policy.yaml"], cwd=tmp, capture_output=True, text=True)
    problems = []
    if run.stdout.strip() != shown["output"]:
        problems.append(f"ergo test prints\n{run.stdout.strip()}\nand the page shows\n{shown['output']}")
    if run.returncode != shown["exit"]:
        problems.append(f"ergo test exits {run.returncode}, and the page shows {shown['exit']}")
    if problems:
        print("\n".join(problems))
        raise SystemExit(1)
    print("The tests example matches what ergo test prints")


main()
