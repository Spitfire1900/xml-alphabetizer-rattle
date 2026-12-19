"""Check the Rattle port against the Python one, on generated documents.

    python3 tests/compare_with_python.py PATH/TO/xml-alphabetizer [COUNT]

Each document is sorted by the port's executable, in a folder of its own, and by
sort_file in reference_sorter.py, the Python port's sorter, with the same options. Their
outputs must be equal, and so must the result.xml that each writes. Needs lxml.
"""

import random
import subprocess
import sys
import tempfile
from pathlib import Path

from lxml import etree

from reference_sorter import AttributeOrder
from reference_sorter import SortOptions
from reference_sorter import sort_file

NAMES = ['a', 'b', 'B', 'item', 'Item', 'ITEM', 'z', 'Zeta', 'x1', 'x-2', 'x.3', '_u',
         'é', 'Éclair', 'straße', 'strasse', 'ß', 'Ω', 'ω', 'ﬁ', 'fi', 'Σ', 'ς']
VALUES = ['1', '2', '10', 'b', 'B', 'a b', 'x<y', 'q"t', "a'p", 'amp&', 'tab\tnl\n', 'é', '']
TEXTS = ['', ' ', '\n  ', 'text', ' padded ', 'a<b>c&d', 'é', 'line\nbreak', 'q"\'']
NAMESPACES = [('p', 'urn:p'), ('q', 'urn:q'), ('', 'urn:default')]
ORDERS = {'none': AttributeOrder.NONE, 'ascending': AttributeOrder.ASCENDING,
          'descending': AttributeOrder.DESCENDING}


def escape(text, quote=False):
    text = text.replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;')
    if quote:
        text = text.replace('"', '&quot;').replace('\t', '&#9;').replace('\n', '&#10;')
    return text


def element(rng, depth, in_scope):
    """Write a random element whose prefixes are all declared."""
    declared = []
    if rng.random() < 0.15:
        prefix, uri = rng.choice(NAMESPACES)
        if rng.random() < 0.3:
            uri += '2'
        declared.append((prefix, uri))
    scope = in_scope | {prefix for prefix, _ in declared}
    prefixes = [prefix for prefix in scope if prefix]

    name = rng.choice(NAMES)
    if prefixes and rng.random() < 0.3:
        name = f'{rng.choice(prefixes)}:{name}'
    parts = [f'<{name}']
    for prefix, uri in declared:
        attribute = f'xmlns:{prefix}' if prefix else 'xmlns'
        parts.append(f' {attribute}="{escape(uri, True)}"')
    used = set()
    for _ in range(rng.randrange(4)):
        attribute = rng.choice(['k', 'id', 'K', 'name', 'é', 'b', 'a'])
        if prefixes and rng.random() < 0.2:
            attribute = f'{rng.choice(prefixes)}:{attribute}'
        if attribute in used:
            continue
        used.add(attribute)
        parts.append(f' {attribute}="{escape(rng.choice(VALUES), True)}"')

    children = rng.randrange(5) if depth < 4 and rng.random() < 0.7 else 0
    if not children and rng.random() < 0.3:
        parts.append('/>')
        return ''.join(parts)
    parts.append('>')
    for _ in range(children):
        if rng.random() < 0.3:
            parts.append(escape(rng.choice(TEXTS)))
        if rng.random() < 0.1:
            parts.append('<!-- note -->')
        parts.append(element(rng, depth + 1, scope))
    text = rng.choice(TEXTS)
    if rng.random() < 0.1:
        parts.append(f'<![CDATA[{text}]]>')
    else:
        parts.append(escape(text))
    parts.append(f'</{name}>')
    return ''.join(parts)


def document(rng):
    prolog = '<?xml version="1.0" encoding="UTF-8"?>\n' if rng.random() < 0.5 else ''
    return prolog + element(rng, 0, set()) + '\n'


def options(rng):
    depth = rng.choice([0, 0, 1, 2, -1])
    attribute = rng.choice(['', '', 'k', 'id', 'name'])
    order = rng.choice(list(ORDERS))
    return depth, attribute, order


def compare(executable, text, depth, attribute, order):
    """Return a description of how the two disagree, or None."""
    with tempfile.TemporaryDirectory() as folder:
        source = Path(folder, 'in.xml')
        source.write_text(text, encoding='utf-8')
        expected = sort_file(source, Path(folder, 'expected.xml'),
                             SortOptions(depth, attribute, ORDERS[order]))
        run = subprocess.run(
            [executable, '--min-depth', str(depth), '--sort-attribute', attribute,
             '--attribute-order', order, 'in'],
            cwd=folder, capture_output=True, check=False)
        output = run.stdout.decode('utf-8')
        saved = Path(folder, 'result.xml')
        if run.returncode != 0:
            return f'exit status {run.returncode}: {run.stderr.decode()}'
        if output != expected:
            return f'printed\n{output}\nexpected\n{expected}'
        if saved.read_text(encoding='utf-8') != expected:
            return 'result.xml differs from what it printed'
    return None


def main():
    executable = str(Path(sys.argv[1]).resolve())
    count = int(sys.argv[2]) if len(sys.argv) > 2 else 500
    rng = random.Random(1)
    failures = compared = 0
    for number in range(count):
        text = document(rng)
        try:
            etree.fromstring(text.encode())
        except etree.XMLSyntaxError:
            continue
        compared += 1
        depth, attribute, order = options(rng)
        problem = compare(executable, text, depth, attribute, order)
        if problem:
            failures += 1
            print(f'--- document {number}, depth={depth} attribute={attribute!r} '
                  f'order={order}\n{text}\n{problem}')
            if failures >= 5:
                break
    print(f'{compared} documents compared, {failures} differences')
    sys.exit(1 if failures else 0)


if __name__ == '__main__':
    main()
