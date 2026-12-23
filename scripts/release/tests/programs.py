"""Invented programs for the tests: the smallest ELF, Mach-O and PE files that say what a real
one says of the system it needs. None of them runs."""
import struct


def linux_program(needed, libraries=("libc.so.6",)):
    """Return an ELF program that loads `libraries` and needs `{version: symbols}` of `libc.so.6`."""
    names = bytearray(b"\0")

    def name(text):
        position = len(names)
        names.extend(text.encode("utf-8") + b"\0")
        return position

    dynamic = b"".join(struct.pack("<QQ", 1, name(library)) for library in libraries)
    symbols, versions = bytes(24), struct.pack("<H", 0)
    entries = b""
    for position, (version, functions) in enumerate(needed.items()):
        index = position + 2
        following = 16 if position + 1 < len(needed) else 0
        entries += struct.pack("<IHHII", 0, 0, index, name(version), following)
        for function in functions:
            symbols += struct.pack("<IBBHQQ", name(function), 0, 0, 0, 0, 0)
            versions += struct.pack("<H", index)
    header = struct.pack("<HHIII", 1, len(needed), name("libc.so.6"), 16, 0)
    strings = 5
    sections = [(0, 0, b""), (6, strings, dynamic), (11, strings, symbols),
                (0x6FFFFFFF, 2, versions), (0x6FFFFFFE, strings, header + entries),
                (3, 0, bytes(names))]
    contents, table = b"", b""
    for kind, link, content in sections:
        table += struct.pack("<IIQQQQIIQQ", 0, kind, 0, 0, 64 + len(contents), len(content),
                             link, 0, 0, 0)
        contents += content
    start = 64 + len(contents)
    head = b"\x7fELF\x02\x01\x01" + bytes(9) + struct.pack(
        "<HHIQQQIHHHHHH", 3, 62, 1, 0, 0, start, 0, 64, 0, 0, 64, len(sections), strings)
    return head + contents + table


def macos_program(major, minor=0):
    """Return a Mach-O program whose oldest system is macOS `major`.`minor`."""
    command = struct.pack("<6I", 0x32, 24, 1, major << 16 | minor << 8, 26 << 16, 0)
    return struct.pack("<8I", 0xFEEDFACF, 0x0100000C, 0, 2, 1, len(command), 0, 0) + command


def windows_program(system=(6, 0), libraries=("KERNEL32.dll",)):
    """Return a PE program whose oldest system is `system` and that loads `libraries`."""
    address, raw = 0x1000, 0x200
    names, table = b"", b""
    start = address + 20 * (len(libraries) + 1)
    for library in libraries:
        table += struct.pack("<5I", 0, 0, 0, start + len(names), 0)
        names += library.encode("ascii") + b"\0"
    imports = table + bytes(20) + names
    optional = bytearray(240)
    struct.pack_into("<H", optional, 0, 0x20B)
    struct.pack_into("<HH", optional, 40, *system)
    struct.pack_into("<HH", optional, 48, *system)
    struct.pack_into("<II", optional, 120, address, len(imports))
    section = b".rdata\0\0" + struct.pack("<4I", len(imports), address, len(imports), raw) + bytes(16)
    head = b"MZ" + bytes(58) + struct.pack("<I", 64)
    head += b"PE\0\0" + struct.pack("<HHIIIHH", 0x8664, 1, 0, 0, 0, len(optional), 2)
    return (head + bytes(optional) + section).ljust(raw, b"\0") + imports
