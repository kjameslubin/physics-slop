"""Exercise only three preset directory changes in a disposable zsh process."""
from pathlib import Path
import subprocess
import tempfile

SHELL = r"""
chpwd() { (( ++changed )); }
builtin cd a || exit 1
for arg in ../b missing -; do
  changed=0
  builtin cd -- "$arg" >/dev/null 2>&1
  rc=$?
  printf '%s | %s | %s | %s | %s\n' "$arg" "$rc" "$changed" "${PWD:t}" "${OLDPWD:t}"
done
"""

def main():
    with tempfile.TemporaryDirectory() as d:
        for name in ("a", "b"):
            (Path(d) / name).mkdir()
        output = subprocess.run(
            ["/bin/zsh", "-dfc", SHELL], cwd=d,
            env={"HOME": d, "LC_ALL": "C", "PATH": "/usr/bin:/bin"},
            check=True, capture_output=True, text=True,
        ).stdout.splitlines()
    assert output == ["../b | 0 | 1 | b | a", "missing | 1 | 0 | b | a", "- | 0 | 1 | a | b"]
    print("operand | status | chpwd count | current | previous")
    print(*output, sep="\n")

if __name__ == "__main__":
    main()
