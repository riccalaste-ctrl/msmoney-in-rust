// QR code per il pairing: generatore minimo, modalità byte, correzione L.
// Nessuna dipendenza: nel progetto non è approvata una libreria QR, quindi il
// codice vive qui ed è coperto da un test di decodifica (scripts/qr-check).
//
// Il codice è la specifica ISO/IEC 18004 ridotta a ciò che serve a un URL:
// - versioni 1–9 (fino a 232 byte), sufficienti a `cifra://pair?...`;
// - una sola maschera (0): è una scelta valida, la maschera è dichiarata nei
//   bit di formato e ogni lettore la applica.

/** Capacità in byte di dati per versione, correzione L. */
const DATA_BYTES = [19, 34, 55, 80, 108, 136, 156, 194, 232];
/** Codeword di correzione per blocco, correzione L. */
const EC_PER_BLOCK = [7, 10, 15, 20, 26, 18, 20, 24, 30];
/** Blocchi per versione, correzione L (tutti uguali per le versioni 1–9). */
const BLOCKS = [1, 1, 1, 1, 1, 2, 2, 2, 2];
/** Centri dei pattern di allineamento. */
const ALIGNMENT = [
  [],
  [6, 18],
  [6, 22],
  [6, 26],
  [6, 30],
  [6, 34],
  [6, 22, 38],
  [6, 24, 42],
  [6, 26, 46],
];

function gfMul(a: number, b: number): number {
  let result = 0;
  let x = a;
  let y = b;
  while (y > 0) {
    if (y & 1) result ^= x;
    x <<= 1;
    if (x & 0x100) x ^= 0x11d;
    y >>= 1;
  }
  return result;
}

function generator(degree: number): number[] {
  let poly = [1];
  for (let index = 0; index < degree; index += 1) {
    const next = new Array(poly.length + 1).fill(0);
    for (let i = 0; i < poly.length; i += 1) {
      next[i] ^= poly[i];
      next[i + 1] ^= gfMul(poly[i], expOf(index));
    }
    poly = next;
  }
  return poly;
}

/** α^power nella GF(256) del QR. */
function expOf(power: number): number {
  let value = 1;
  for (let index = 0; index < power; index += 1) {
    value <<= 1;
    if (value & 0x100) value ^= 0x11d;
  }
  return value;
}

function rsEncode(data: number[], ecLength: number): number[] {
  const poly = generator(ecLength);
  const remainder = new Array(ecLength).fill(0);
  for (const byte of data) {
    const factor = byte ^ remainder[0];
    remainder.shift();
    remainder.push(0);
    for (let index = 0; index < ecLength; index += 1) {
      remainder[index] ^= gfMul(poly[index + 1], factor);
    }
  }
  return remainder;
}

/** Bit di formato per correzione L e maschera 0 (15 bit, ISO 18004 §8.9). */
function formatBits(): number[] {
  const data = (0b01 << 3) | 0; // L = 01, maschera 0
  let value = data << 10;
  for (let bit = 14; bit >= 10; bit -= 1) {
    if ((value >> bit) & 1) value ^= 0b10100110111 << (bit - 10);
  }
  const total = ((data << 10) | value) ^ 0b101010000010010;
  return Array.from({ length: 15 }, (_, index) => (total >> (14 - index)) & 1);
}

function versionBits(version: number): number[] {
  let value = version << 12;
  for (let bit = 17; bit >= 12; bit -= 1) {
    if ((value >> bit) & 1) value ^= 0b1111100100101 << (bit - 12);
  }
  const total = (version << 12) | value;
  return Array.from({ length: 18 }, (_, index) => (total >> (17 - index)) & 1);
}

export interface QrMatrix {
  size: number;
  /** `true` = modulo scuro. */
  cells: boolean[][];
}

function blank(size: number): { cells: boolean[][]; used: boolean[][] } {
  const cells = Array.from({ length: size }, () => new Array<boolean>(size).fill(false));
  const used = Array.from({ length: size }, () => new Array<boolean>(size).fill(false));
  return { cells, used };
}

function placeFinder(cells: boolean[][], used: boolean[][], row: number, col: number): void {
  for (let r = -1; r <= 7; r += 1) {
    for (let c = -1; c <= 7; c += 1) {
      const y = row + r;
      const x = col + c;
      if (y < 0 || x < 0 || y >= cells.length || x >= cells.length) continue;
      const dark =
        (r >= 0 && r <= 6 && (c === 0 || c === 6)) ||
        (c >= 0 && c <= 6 && (r === 0 || r === 6)) ||
        (r >= 2 && r <= 4 && c >= 2 && c <= 4);
      cells[y][x] = dark;
      used[y][x] = true;
    }
  }
}

function placeAlignment(cells: boolean[][], used: boolean[][], row: number, col: number): void {
  for (let r = -2; r <= 2; r += 1) {
    for (let c = -2; c <= 2; c += 1) {
      const dark = Math.max(Math.abs(r), Math.abs(c)) !== 1;
      cells[row + r][col + c] = dark;
      used[row + r][col + c] = true;
    }
  }
}

/** Costruisce la matrice del QR per un testo UTF-8 (modalità byte). */
export function qrMatrix(text: string): QrMatrix {
  const bytes = Array.from(new TextEncoder().encode(text));
  const version = DATA_BYTES.findIndex((capacity) => capacity >= bytes.length + 2) + 1;
  if (version < 1) throw new Error("testo troppo lungo per il QR del pairing");
  const capacity = DATA_BYTES[version - 1];
  const size = 17 + version * 4;
  const { cells, used } = blank(size);

  // Pattern fissi.
  placeFinder(cells, used, 0, 0);
  placeFinder(cells, used, 0, size - 7);
  placeFinder(cells, used, size - 7, 0);
  for (let index = 8; index < size - 8; index += 1) {
    const dark = index % 2 === 0;
    if (!used[6][index]) {
      cells[6][index] = dark;
      used[6][index] = true;
    }
    if (!used[index][6]) {
      cells[index][6] = dark;
      used[index][6] = true;
    }
  }
  const centers = ALIGNMENT[version - 1];
  for (const row of centers) {
    for (const col of centers) {
      const nearFinder =
        (row === 6 && col === 6) ||
        (row === 6 && col === size - 7) ||
        (row === size - 7 && col === 6);
      if (!nearFinder) placeAlignment(cells, used, row, col);
    }
  }
  // Modulo sempre scuro accanto ai finder.
  cells[size - 8][8] = true;
  used[size - 8][8] = true;
  // Aree dei bit di formato: riservate qui, riempite alla fine.
  for (let index = 0; index < 9; index += 1) {
    const reserved: [number, number][] = [
      [8, index],
      [index, 8],
    ];
    for (const [r, c] of reserved) {
      if (r < size && c < size && !(r === 6 && c === 6)) used[r][c] = true;
    }
  }
  for (let index = 0; index < 8; index += 1) {
    used[8][size - 1 - index] = true;
    used[size - 1 - index][8] = true;
  }
  if (version >= 7) {
    for (let index = 0; index < 6; index += 1) {
      for (let inner = 0; inner < 3; inner += 1) {
        used[index][size - 11 + inner] = true;
        used[size - 11 + inner][index] = true;
      }
    }
  }

  // Flusso di dati: modalità byte, conteggio, dati, terminatore, riempimento.
  const bits: number[] = [];
  const push = (value: number, length: number): void => {
    for (let bit = length - 1; bit >= 0; bit -= 1) bits.push((value >> bit) & 1);
  };
  push(0b0100, 4);
  push(bytes.length, 8);
  for (const byte of bytes) push(byte, 8);
  const dataBits = capacity * 8;
  const terminator = Math.min(4, dataBits - bits.length);
  push(0, terminator);
  while (bits.length % 8 !== 0) bits.push(0);
  const codewords: number[] = [];
  for (let index = 0; index < bits.length; index += 8) {
    let value = 0;
    for (let bit = 0; bit < 8; bit += 1) value = (value << 1) | bits[index + bit];
    codewords.push(value);
  }
  const pad = [0xec, 0x11];
  let padIndex = 0;
  while (codewords.length < capacity) {
    codewords.push(pad[padIndex % 2]);
    padIndex += 1;
  }

  // Blocchi con correzione e interlacciamento.
  const blockCount = BLOCKS[version - 1];
  const ecLength = EC_PER_BLOCK[version - 1];
  const dataPerBlock = capacity / blockCount;
  const blocks: number[][] = [];
  const ecBlocks: number[][] = [];
  for (let index = 0; index < blockCount; index += 1) {
    const slice = codewords.slice(index * dataPerBlock, (index + 1) * dataPerBlock);
    blocks.push(slice);
    ecBlocks.push(rsEncode(slice, ecLength));
  }
  const stream: number[] = [];
  for (let index = 0; index < dataPerBlock; index += 1) {
    for (const block of blocks) stream.push(block[index]);
  }
  for (let index = 0; index < ecLength; index += 1) {
    for (const block of ecBlocks) stream.push(block[index]);
  }

  // Posizionamento a zig-zag, dal basso a destra.
  let bitIndex = 0;
  const nextBit = (): number => {
    if (bitIndex >= stream.length * 8) return 0;
    const byte = stream[bitIndex >> 3];
    const bit = (byte >> (7 - (bitIndex & 7))) & 1;
    bitIndex += 1;
    return bit;
  };
  let upward = true;
  for (let col = size - 1; col > 0; col -= 2) {
    if (col === 6) col -= 1;
    for (let step = 0; step < size; step += 1) {
      const row = upward ? size - 1 - step : step;
      for (const offset of [0, 1]) {
        const x = col - offset;
        if (used[row][x]) continue;
        const bit = nextBit();
        // Maschera 0: (riga + colonna) pari.
        cells[row][x] = ((row + col - offset) % 2 === 0) !== (bit === 1);
      }
    }
    upward = !upward;
  }

  // Bit di formato (maschera 0, correzione L).
  const format = formatBits();
  const formatPositions: [number, number][] = [
    [8, 0], [8, 1], [8, 2], [8, 3], [8, 4], [8, 5], [8, 7], [8, 8],
    [7, 8], [5, 8], [4, 8], [3, 8], [2, 8], [1, 8], [0, 8],
  ];
  formatPositions.forEach(([row, col], index) => {
    cells[row][col] = format[index] === 1;
  });
  const mirror: [number, number][] = [
    [size - 1, 8], [size - 2, 8], [size - 3, 8], [size - 4, 8], [size - 5, 8],
    [size - 6, 8], [size - 7, 8],
    [8, size - 8], [8, size - 7], [8, size - 6], [8, size - 5], [8, size - 4],
    [8, size - 3], [8, size - 2], [8, size - 1],
  ];
  mirror.forEach(([row, col], index) => {
    cells[row][col] = format[index] === 1;
  });

  if (version >= 7) {
    const info = versionBits(version);
    for (let index = 0; index < 18; index += 1) {
      const bit = info[17 - index] === 1;
      const row = Math.floor(index / 3);
      const col = size - 11 + (index % 3);
      cells[row][col] = bit;
      cells[col][row] = bit;
    }
  }

  return { size, cells };
}

/** SVG pronto da inserire nel DOM: nessuna canvas, nessun ridisegno. */
export function qrSvg(text: string, pixels = 220): string {
  const { size, cells } = qrMatrix(text);
  const quiet = 4;
  const total = size + quiet * 2;
  const paths: string[] = [];
  for (let row = 0; row < size; row += 1) {
    for (let col = 0; col < size; col += 1) {
      if (cells[row][col]) paths.push(`M${col + quiet} ${row + quiet}h1v1h-1z`);
    }
  }
  return `<svg class="qr" viewBox="0 0 ${total} ${total}" width="${pixels}" height="${pixels}" role="img" aria-label="Codice QR di pairing" shape-rendering="crispEdges"><rect width="${total}" height="${total}" rx="1" fill="#fff"/><path d="${paths.join("")}" fill="#10130f"/></svg>`;
}
