#!/usr/bin/env python3
"""Render ciphertext for the Polish "czekoladka" cipher as a transparent PNG."""

from __future__ import annotations

import argparse
import math
import unicodedata
from pathlib import Path

from PIL import Image, ImageDraw


PAIRS = ("AB", "CD", "EF", "GH", "IJ", "KL", "MN", "OP", "RS")
DEFAULT_SIZE = 120
DEFAULT_GAP = 30
DEFAULT_ROW_GAP = 30
DEFAULT_PADDING = 0
DEFAULT_SUPERSAMPLING = 4
POLISH_TRANSLATION = str.maketrans(
    {
        "ą": "a",
        "ć": "c",
        "ę": "e",
        "ł": "l",
        "ń": "n",
        "ó": "o",
        "ś": "s",
        "ź": "z",
        "ż": "z",
        "Ą": "A",
        "Ć": "C",
        "Ę": "E",
        "Ł": "L",
        "Ń": "N",
        "Ó": "O",
        "Ś": "S",
        "Ź": "Z",
        "Ż": "Z",
    }
)


def normalize_text(text: str) -> list[str]:
    text = text.translate(POLISH_TRANSLATION)
    text = unicodedata.normalize("NFKD", text).encode("ascii", "ignore").decode("ascii")

    letters: list[str] = []
    unsupported: list[str] = []
    alphabet = {letter for pair in PAIRS for letter in pair} | {"T", "U", "W", "Y", "Z"}

    for char in text.upper():
        if char.isalpha():
            if char in alphabet:
                letters.append(char)
            else:
                unsupported.append(char)

    if unsupported:
        bad = ", ".join(sorted(set(unsupported)))
        raise ValueError(f"unsupported letter(s) for this cipher alphabet: {bad}")

    return letters


def draw_grid_symbol(draw: ImageDraw.ImageDraw, letter: str, x: int, y: int, size: int, stroke: int) -> None:
    pair_index = next(i for i, pair in enumerate(PAIRS) if letter in pair)
    row, col = divmod(pair_index, 3)
    is_second = PAIRS[pair_index].index(letter) == 1

    left = x + round(size * 0.17)
    right = x + round(size * 0.83)
    top = y + round(size * 0.11)
    bottom = y + round(size * 0.89)

    color = (0, 0, 0, 255)
    if row > 0:
        draw.line((left, top, right, top), fill=color, width=stroke)
    if row < 2:
        draw.line((left, bottom, right, bottom), fill=color, width=stroke)
    if col > 0:
        draw.line((left, top, left, bottom), fill=color, width=stroke)
    if col < 2:
        draw.line((right, top, right, bottom), fill=color, width=stroke)

    dot_x = x + round(size * (0.37 if not is_second else 0.63))
    dot_y = y + round(size * 0.50)
    radius = max(2, round(size * 0.055))
    draw.ellipse(
        (dot_x - radius, dot_y - radius, dot_x + radius, dot_y + radius),
        fill=color,
    )


def draw_x_symbol(draw: ImageDraw.ImageDraw, letter: str, x: int, y: int, size: int, stroke: int) -> None:
    center_x = x + size // 2
    center_y = y + size // 2
    pad = round(size * 0.11)
    color = (0, 0, 0, 255)

    endpoints = {
        "T": ((x + pad, y + pad), (x + size - pad, y + pad)),
        "U": ((x + size - pad, y + pad), (x + size - pad, y + size - pad)),
        "W": ((x + size - pad, y + size - pad), (x + pad, y + size - pad)),
        "Y": ((x + pad, y + size - pad), (x + pad, y + pad)),
    }

    for point in endpoints[letter]:
        draw.line((point[0], point[1], center_x, center_y), fill=color, width=stroke)


def draw_z_symbol(draw: ImageDraw.ImageDraw, x: int, y: int, size: int, stroke: int) -> None:
    pad = round(size * 0.15)
    color = (0, 0, 0, 255)
    draw.ellipse(
        (x + pad, y + pad, x + size - pad, y + size - pad),
        outline=color,
        width=stroke,
    )


def render_czekoladka(
    text: str,
    output_path: Path,
    *,
    max_per_row: int = 8,
    size: int = DEFAULT_SIZE,
    gap: int = DEFAULT_GAP,
    row_gap: int = DEFAULT_ROW_GAP,
    padding: int = DEFAULT_PADDING,
    scale: int = DEFAULT_SUPERSAMPLING,
) -> None:
    letters = normalize_text(text)
    if not letters:
        raise ValueError("input does not contain any encodable letters")
    if max_per_row < 1:
        raise ValueError("max_per_row must be at least 1")

    rows = math.ceil(len(letters) / max_per_row)
    columns = min(max_per_row, len(letters))
    width = padding * 2 + columns * size + (columns - 1) * gap
    height = padding * 2 + rows * size + (rows - 1) * row_gap

    image = Image.new("RGBA", (width * scale, height * scale), (255, 255, 255, 0))
    draw = ImageDraw.Draw(image)
    stroke = max(1, round(size * 0.05 * scale))

    for index, letter in enumerate(letters):
        row, col = divmod(index, max_per_row)
        x = (padding + col * (size + gap)) * scale
        y = (padding + row * (size + row_gap)) * scale
        scaled_size = size * scale

        if any(letter in pair for pair in PAIRS):
            draw_grid_symbol(draw, letter, x, y, scaled_size, stroke)
        elif letter in {"T", "U", "W", "Y"}:
            draw_x_symbol(draw, letter, x, y, scaled_size, stroke)
        else:
            draw_z_symbol(draw, x, y, scaled_size, stroke)

    image = image.resize((width, height), Image.Resampling.LANCZOS)
    output_path.parent.mkdir(parents=True, exist_ok=True)
    image.save(output_path)


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description='Render a transparent PNG for the Polish "czekoladka" cipher.'
    )
    parser.add_argument("text", help="cleartext to encode")
    parser.add_argument("output", type=Path, help="output PNG path")
    parser.add_argument("--max-per-row", type=int, default=8, help="encoded letters per row")
    parser.add_argument("--size", type=int, default=DEFAULT_SIZE, help="symbol box size in pixels")
    parser.add_argument("--gap", type=int, default=DEFAULT_GAP, help="horizontal gap between symbols")
    parser.add_argument("--row-gap", type=int, default=DEFAULT_ROW_GAP, help="vertical gap between rows")
    parser.add_argument("--padding", type=int, default=DEFAULT_PADDING, help="transparent padding around the image")
    parser.add_argument(
        "--supersampling",
        type=int,
        default=DEFAULT_SUPERSAMPLING,
        help="internal render scale used for anti-aliasing",
    )
    return parser.parse_args()


def main() -> None:
    args = parse_args()
    try:
        render_czekoladka(
            args.text,
            args.output,
            max_per_row=args.max_per_row,
            size=args.size,
            gap=args.gap,
            row_gap=args.row_gap,
            padding=args.padding,
            scale=args.supersampling,
        )
    except ValueError as exc:
        raise SystemExit(f"error: {exc}") from exc


if __name__ == "__main__":
    main()
