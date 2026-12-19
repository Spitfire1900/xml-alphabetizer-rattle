"""Sort XML elements and attributes.

Changed December 2026: ported to Python from XMLSorter/XmlSort.cs in
https://github.com/jafin/XML-Sorter, a fork of XML Alphabetizer by
Matt Heidenreich. Licensed under CPOL 1.02 (see LICENSE.txt).

Copied unchanged, apart from this note, from xml_alphabetizer/sorter.py in
https://github.com/Spitfire1900/xml-alphabetizer-py at commit 6bb29bd, the
Python port that this one is ported from. tests/compare_with_python.py checks
the Rattle port against it.
"""

from dataclasses import dataclass
from enum import IntEnum

from lxml import etree


class AttributeOrder(IntEnum):
    """How to order each element's attributes."""

    NONE = 0
    ASCENDING = 1
    DESCENDING = 2


@dataclass(frozen=True)
class SortOptions:
    """The settings chosen by the user.

    min_depth: only elements deeper than this are reordered (the root is 0).
    sort_attribute: order elements by this attribute's value, when they have it.
    attribute_order: how to order the attributes within each element.
    """

    min_depth: int = 0
    sort_attribute: str = ''
    attribute_order: AttributeOrder = AttributeOrder.NONE


def sort_file(source, destination, options=SortOptions()):
    """Sort the XML file ``source``, write it to ``destination`` and return it."""
    with open(source, 'rb') as stream:
        root = etree.parse(stream).getroot()

    sorted_root = sort_element(root, options)
    output = etree.tostring(sorted_root, pretty_print=True, encoding='unicode')

    with open(destination, 'w', encoding='utf-8') as stream:
        stream.write(output)
    return output


def sort_element(element, options=SortOptions(), depth=0):
    """Return a sorted copy of ``element`` and everything inside it."""
    child_depth = depth + 1

    def child_key(child):
        if child_depth <= options.min_depth:
            # Equal keys leave the children in their original order.
            return ()
        return _collation_key(_sort_name(child, options.sort_attribute))

    # "*" selects child elements only, skipping comments and the like.
    children = element.iterchildren('*')
    sorted_children = [
        sort_element(child, options, child_depth)
        for child in sorted(children, key=child_key)
    ]

    copy = etree.Element(element.tag, nsmap=element.nsmap)
    _copy_attributes(element, copy, options.attribute_order)
    copy.extend(sorted_children)
    if not sorted_children:
        copy.text = _leaf_text(element)
    return copy


def _sort_name(element, sort_attribute):
    """Return the chosen attribute's value, or the tag if it is not there."""
    if sort_attribute and sort_attribute in element.attrib:
        return element.get(sort_attribute)
    return element.tag


def _collation_key(text):
    """Approximate .NET ordering: ignore case, then put lowercase first."""
    ignoring_case = text.casefold()
    lowercase_first = text.swapcase()  # Breaks ties: "b" before "B".
    return ignoring_case, lowercase_first


def _copy_attributes(source, target, order):
    """Copy the attributes of ``source`` to ``target`` in the requested order."""
    names = source.keys()
    if order != AttributeOrder.NONE:
        descending = order == AttributeOrder.DESCENDING
        names = sorted(names, key=_collation_key, reverse=descending)

    for name in names:
        target.set(name, source.get(name))


def _leaf_text(element):
    """Return the text of an element with no child elements, or None if blank."""
    text = ''.join(element.xpath('text()'))
    return text if text.strip() else None
