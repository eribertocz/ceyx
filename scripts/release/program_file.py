"""What a program file needs of the system it runs on, read from its bytes (REL-1.7).

`ElfProgram` reads the libraries and the symbol versions of a Linux program from its section
headers, `macos_versions` the oldest macOS of a Mach-O program from its load commands, and
`windows_program` the versions and the libraries of a Windows program from its headers. Each
raises FormatError for a file that is not of its format: what cannot be read is not proved.
"""
import struct
from typing import NamedTuple

SECTION_DYNAMIC = 6
SECTION_DYNAMIC_SYMBOLS = 11
SECTION_VERSIONS_NEEDED = 0x6FFFFFFE
SECTION_SYMBOL_VERSIONS = 0x6FFFFFFF
DYNAMIC_NEEDED = 1
HIDDEN_VERSION = 0x8000
MACHO_64 = 0xFEEDFACF
COMMAND_BUILD_VERSION = 0x32
COMMAND_MINIMUM_MACOS = 0x24
PLATFORM_MACOS = 1
PE32_PLUS = 0x20B


class FormatError(ValueError):
    """The file is not a program of the format its platform uses."""


class Section(NamedTuple):
    """One section of an ELF file: its type, the section it links to and its bytes."""

    kind: int
    link: int
    content: bytes


class NeededVersion(NamedTuple):
    """A symbol version a program needs, the library that gives it and the symbols that use it."""

    library: str
    version: str
    symbols: tuple


def _text(content, offset):
    """Return the text that ends in a zero byte at `offset` of `content`."""
    end = content.find(b"\0", offset)
    if offset >= len(content) or end < 0:
        raise FormatError("a name is outside its table")
    return content[offset:end].decode("utf-8", errors="replace")


class ElfProgram:
    """A Linux program of 64 bits: the libraries and the symbol versions it needs."""

    def __init__(self, content):
        """Read the section headers of `content`."""
        if content[:6] != b"\x7fELF\x02\x01":
            raise FormatError("not a Linux program of 64 bits")
        try:
            self._sections = self._read_sections(content)
            self.libraries = self._read_libraries()
            self.versions = self._read_versions()
        except (struct.error, IndexError) as error:
            raise FormatError(f"a broken Linux program: {error}") from error

    @staticmethod
    def _read_sections(content):
        """Return every section of the file."""
        start, = struct.unpack_from("<Q", content, 40)
        size, count = struct.unpack_from("<HH", content, 58)
        if start == 0 or count == 0:
            raise FormatError("a Linux program without section headers")
        sections = []
        for index in range(count):
            _, kind, _, _, offset, length, link = struct.unpack_from(
                "<IIQQQQI", content, start + index * size)
            sections.append(Section(kind, link, content[offset:offset + length]))
        return sections

    def _one(self, kind):
        """Return the one section of a type and the names it links to, or None twice."""
        found = [section for section in self._sections if section.kind == kind]
        if len(found) > 1:
            raise FormatError("a Linux program with a section twice")
        return (found[0], self._sections[found[0].link].content) if found else (None, None)

    def _read_libraries(self):
        """Return the names of the libraries the program loads."""
        dynamic, names = self._one(SECTION_DYNAMIC)
        if dynamic is None:
            return []
        entries = struct.iter_unpack("<QQ", dynamic.content)
        return [_text(names, value) for tag, value in entries if tag == DYNAMIC_NEEDED]

    def _symbols_by_version(self):
        """Return the names of the symbols of each version index."""
        symbols, names = self._one(SECTION_DYNAMIC_SYMBOLS)
        versions, _ = self._one(SECTION_SYMBOL_VERSIONS)
        found = {}
        if symbols is None or versions is None:
            return found
        indexes = struct.iter_unpack("<H", versions.content)
        for (index,), symbol in zip(indexes, struct.iter_unpack("<IBBHQQ", symbols.content)):
            found.setdefault(index & ~HIDDEN_VERSION, []).append(_text(names, symbol[0]))
        return found

    def _read_versions(self):
        """Return every symbol version the program needs, with the symbols that need it."""
        needed, names = self._one(SECTION_VERSIONS_NEEDED)
        if needed is None:
            return []
        symbols = self._symbols_by_version()
        found, position = [], 0
        while True:
            _, count, library, first, following = struct.unpack_from(
                "<HHIII", needed.content, position)
            entry = position + first
            for _ in range(count):
                _, _, index, name, after = struct.unpack_from("<IHHII", needed.content, entry)
                found.append(NeededVersion(_text(names, library), _text(names, name),
                                           tuple(sorted(symbols.get(index, [])))))
                entry += after
            if following == 0:
                return found
            position += following


def macos_versions(content):
    """Return the oldest macOS, `(major, minor)`, each load command of a Mach-O program states."""
    try:
        magic, _, _, _, count = struct.unpack_from("<5I", content)
        if magic != MACHO_64:
            raise FormatError("not a macOS program of 64 bits")
        found, position = [], 32
        for _ in range(count):
            command, size, first, second = struct.unpack_from("<4I", content, position)
            if command == COMMAND_BUILD_VERSION and first == PLATFORM_MACOS:
                found.append((second >> 16, second >> 8 & 0xFF))
            elif command == COMMAND_MINIMUM_MACOS:
                found.append((first >> 16, first >> 8 & 0xFF))
            position += size
    except struct.error as error:
        raise FormatError(f"a broken macOS program: {error}") from error
    if not found:
        raise FormatError("a macOS program that states no oldest system")
    return found


class WindowsProgram(NamedTuple):
    """The oldest Windows a program states, twice in its headers, and the libraries it loads."""

    system: tuple
    subsystem: tuple
    libraries: list


def _imports(content, sections, address):
    """Return the names of the libraries of the import table at `address`."""

    def offset(target):
        for size, start, raw_size, raw in sections:
            if start <= target < start + max(size, raw_size):
                return target - start + raw
        raise FormatError("an address outside every section")

    found, position = [], offset(address)
    while True:
        name = struct.unpack_from("<5I", content, position)[3]
        if name == 0:
            return found
        found.append(_text(content, offset(name)))
        position += 20


def windows_program(content):
    """Return what the headers of a Windows program of 64 bits state."""
    try:
        start, = struct.unpack_from("<I", content, 60)
        count, = struct.unpack_from("<H", content, start + 6)
        optional_size, = struct.unpack_from("<H", content, start + 20)
        optional = start + 24
        magic, = struct.unpack_from("<H", content, optional)
        if content[:2] != b"MZ" or content[start:start + 4] != b"PE\0\0" or magic != PE32_PLUS:
            raise FormatError("not a Windows program of 64 bits")
        system = struct.unpack_from("<HH", content, optional + 40)
        subsystem = struct.unpack_from("<HH", content, optional + 48)
        imports, = struct.unpack_from("<I", content, optional + 120)
        table = optional + optional_size
        sections = [struct.unpack_from("<4I", content, table + index * 40 + 8)
                    for index in range(count)]
        libraries = _imports(content, sections, imports) if imports else []
        return WindowsProgram(system, subsystem, libraries)
    except struct.error as error:
        raise FormatError(f"a broken Windows program: {error}") from error
