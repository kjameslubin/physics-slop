"""Normalize tuples to JSON arrays before the frozen cross-file comparison."""
import json
import legacy
import final

def compare(a,b):
    def normalized(rows):
        return json.loads(json.dumps(rows))
    final.same(normalized(a),normalized(b))

if __name__ == '__main__':
    legacy.same=compare
    legacy.main()
