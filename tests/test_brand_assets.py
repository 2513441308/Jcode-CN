"""Guard the Jcode Desktop app icon assets without requiring a sibling checkout."""
from pathlib import Path
import struct
import unittest
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
SVG = ROOT / "assets/app-icon/icon.svg"
MARK = ROOT / "assets/icons/jcode.svg"
PNG = ROOT / "assets/app-icon/icon-1024.png"
ICO = ROOT / "assets/app-icon/icon.ico"
NS = {"svg": "http://www.w3.org/2000/svg"}


class BrandAssetsTests(unittest.TestCase):
    def test_svg_is_a_red_j_on_a_yellow_blue_gradient(self):
        root = ET.parse(SVG).getroot()
        self.assertEqual(root.attrib["viewBox"], "0 0 1024 1024")
        self.assertEqual(len(root.findall(".//svg:path", NS)), 1)
        self.assertEqual(len(root.findall(".//svg:rect", NS)), 1)
        gradients = root.findall(".//svg:linearGradient", NS)
        self.assertEqual(len(gradients), 2)
        colors = {stop.attrib["stop-color"].upper() for stop in root.findall(".//svg:stop", NS)}
        self.assertIn("#FFCC30", colors)  # yellow
        self.assertIn("#2868F5", colors)  # blue
        self.assertIn("#FF4C3C", colors)  # red
        path = root.find(".//svg:path", NS).attrib
        self.assertEqual(path["stroke"], "url(#red)")
        self.assertEqual(path["fill"], "none")

    def test_in_app_mark_matches_the_app_icon_design(self):
        root = ET.parse(MARK).getroot()
        self.assertEqual(root.attrib["viewBox"], "0 0 512 512")
        self.assertEqual(len(root.findall(".//svg:path", NS)), 1)
        self.assertEqual(len(root.findall(".//svg:rect", NS)), 1)
        colors = {stop.attrib["stop-color"].upper() for stop in root.findall(".//svg:stop", NS)}
        self.assertIn("#FFCC30", colors)
        self.assertIn("#2868F5", colors)
        self.assertIn("#FF4C3C", colors)

    def test_packaging_png_dimensions(self):
        data = PNG.read_bytes()
        self.assertEqual(data[:8], b"\x89PNG\r\n\x1a\n")
        self.assertEqual(struct.unpack(">II", data[16:24]), (1024, 1024))

    def test_windows_ico_is_multi_size(self):
        data = ICO.read_bytes()
        reserved, kind, count = struct.unpack_from("<HHH", data, 0)
        self.assertEqual((reserved, kind), (0, 1))
        sizes = set()
        for index in range(count):
            width, height = struct.unpack_from("<BB", data, 6 + index * 16)
            sizes.add((width or 256, height or 256))
        for expected in [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]:
            self.assertIn(expected, sizes)


if __name__ == "__main__":
    unittest.main()
