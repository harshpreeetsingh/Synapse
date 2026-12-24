import subprocess
import sys
import tempfile
from pathlib import Path

binary = Path(sys.argv[1]).resolve()


def run(*args):
    return subprocess.check_output([binary, *args], cwd=work, text=True, timeout=10)


with tempfile.TemporaryDirectory() as work:
    run('send', 'planner', 'reviewer', '{"task":"audit"}')
    assert 'audit' in run('read', 'reviewer')
    run('ack', 'reviewer', '1')
    assert 'audit' not in run('read', 'reviewer')
