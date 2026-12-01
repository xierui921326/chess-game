import React, { useRef, useEffect, useState } from 'react';
import type { BoardState, PieceType, Position } from '../types';
import './BoardRenderer.css';

export type GameType = 'xiangqi' | 'junqi';

interface BoardRendererProps {
  boardState: BoardState;
  selectedPiece: Position | null;
  legalMoves: Position[];
  onCellClick: (position: Position) => void;
  gameType: GameType;
}

const XIANGQI_ROWS = 10;
const XIANGQI_COLS = 9;
const JUNQI_ROWS = 12;
const JUNQI_COLS = 5;

const MIN_CELL = 22;
const FALLBACK_CELL = 40;
const MIN_PADDING = 16;

interface BoardLayout {
  cellSize: number;
  padding: number;
  pieceRadius: number;
  canvasWidth: number;
  canvasHeight: number;
}

function computeLayout(
  rows: number,
  cols: number,
  availWidth: number,
  availHeight: number,
): BoardLayout {
  const spansX = cols - 1;
  const spansY = rows - 1;

  const fitFromSize = (cellSize: number): BoardLayout => {
    const pieceRadius = Math.max(8, Math.floor(cellSize * (rows > 10 ? 0.42 : 0.38)));
    const padding = Math.max(MIN_PADDING, pieceRadius + 6);
    return {
      cellSize,
      padding,
      pieceRadius,
      canvasWidth: spansX * cellSize + padding * 2,
      canvasHeight: spansY * cellSize + padding * 2,
    };
  };

  if (availWidth <= 0 || availHeight <= 0) {
    return fitFromSize(FALLBACK_CELL);
  }

  // 减去棋盘描边，避免 100% 高度时边框撑破容器
  const maxW = Math.max(1, availWidth - 4);
  const maxH = Math.max(1, availHeight - 4);

  for (let cell = Math.min(96, Math.floor(Math.min(maxW, maxH))); cell >= MIN_CELL; cell--) {
    const layout = fitFromSize(cell);
    if (layout.canvasWidth <= maxW && layout.canvasHeight <= maxH) {
      return layout;
    }
  }

  return fitFromSize(MIN_CELL);
}

const BoardRenderer: React.FC<BoardRendererProps> = ({
  boardState,
  selectedPiece,
  legalMoves,
  onCellClick,
  gameType,
}) => {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const wrapperRef = useRef<HTMLDivElement>(null);
  const rows = gameType === 'xiangqi' ? XIANGQI_ROWS : JUNQI_ROWS;
  const cols = gameType === 'xiangqi' ? XIANGQI_COLS : JUNQI_COLS;
  const [layout, setLayout] = useState<BoardLayout>(() =>
    computeLayout(rows, cols, 0, 0),
  );

  useEffect(() => {
    const wrapper = wrapperRef.current;
    if (!wrapper) return;

    const updateLayout = () => {
      setLayout(computeLayout(rows, cols, wrapper.clientWidth, wrapper.clientHeight));
    };

    updateLayout();
    const ro = new ResizeObserver(updateLayout);
    ro.observe(wrapper);
    return () => ro.disconnect();
  }, [rows, cols]);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const dpr = window.devicePixelRatio || 1;
    canvas.width = Math.round(layout.canvasWidth * dpr);
    canvas.height = Math.round(layout.canvasHeight * dpr);
    canvas.style.width = `${layout.canvasWidth}px`;
    canvas.style.height = `${layout.canvasHeight}px`;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

    ctx.clearRect(0, 0, layout.canvasWidth, layout.canvasHeight);
    ctx.fillStyle = '#f0d9b5';
    ctx.fillRect(0, 0, layout.canvasWidth, layout.canvasHeight);

    drawGrid(ctx, layout, rows, cols, gameType);

    if (gameType === 'xiangqi') {
      drawXiangqiSpecialMarks(ctx, layout);
    } else {
      drawJunqiBoard(ctx, layout, boardState);
    }

    drawLegalMoves(ctx, layout, legalMoves, gameType);

    if (selectedPiece) {
      drawSelectedPiece(ctx, layout, selectedPiece, gameType);
    }

    drawPieces(ctx, layout, boardState, gameType);
  }, [boardState, selectedPiece, legalMoves, gameType, rows, cols, layout]);

  const handleCanvasClick = (event: React.MouseEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const rect = canvas.getBoundingClientRect();
    if (rect.width === 0 || rect.height === 0) return;

    const x = ((event.clientX - rect.left) / rect.width) * layout.canvasWidth;
    const y = ((event.clientY - rect.top) / rect.height) * layout.canvasHeight;

    const col = Math.round((x - layout.padding) / layout.cellSize);
    const row = Math.round((y - layout.padding) / layout.cellSize);

    if (row >= 0 && row < rows && col >= 0 && col < cols) {
      onCellClick({ row, col });
    }
  };

  return (
    <div className="board-renderer" ref={wrapperRef}>
      <div className="board-canvas-wrapper">
        <canvas
          ref={canvasRef}
          width={layout.canvasWidth}
          height={layout.canvasHeight}
          onClick={handleCanvasClick}
          className="board-canvas"
        />
      </div>
    </div>
  );
};

function point(layout: BoardLayout, col: number, row: number) {
  return {
    x: layout.padding + col * layout.cellSize,
    y: layout.padding + row * layout.cellSize,
  };
}

function drawGrid(
  ctx: CanvasRenderingContext2D,
  layout: BoardLayout,
  rows: number,
  cols: number,
  gameType: GameType,
) {
  ctx.strokeStyle = '#000';
  ctx.lineWidth = 1.5;

  for (let i = 0; i < rows; i++) {
    const start = point(layout, 0, i);
    const end = point(layout, cols - 1, i);
    ctx.beginPath();
    ctx.moveTo(start.x, start.y);
    ctx.lineTo(end.x, end.y);
    ctx.stroke();
  }

  if (gameType === 'junqi') {
    return;
  }

  for (let i = 0; i < cols; i++) {
    if (gameType === 'xiangqi') {
      const top = point(layout, i, 0);
      const riverTop = point(layout, i, 4);
      ctx.beginPath();
      ctx.moveTo(top.x, top.y);
      ctx.lineTo(riverTop.x, riverTop.y);
      ctx.stroke();

      const riverBottom = point(layout, i, 5);
      const bottom = point(layout, i, rows - 1);
      ctx.beginPath();
      ctx.moveTo(riverBottom.x, riverBottom.y);
      ctx.lineTo(bottom.x, bottom.y);
      ctx.stroke();
    }
    // 军棋棋盘由 drawJunqiBoard 单独绘制
  }
}

function drawXiangqiSpecialMarks(ctx: CanvasRenderingContext2D, layout: BoardLayout) {
  ctx.strokeStyle = '#000';
  ctx.lineWidth = 1.5;

  const drawPalace = (topRow: number) => {
    const a = point(layout, 3, topRow);
    const b = point(layout, 5, topRow + 2);
    ctx.beginPath();
    ctx.moveTo(a.x, a.y);
    ctx.lineTo(b.x, b.y);
    ctx.stroke();

    const c = point(layout, 5, topRow);
    const d = point(layout, 3, topRow + 2);
    ctx.beginPath();
    ctx.moveTo(c.x, c.y);
    ctx.lineTo(d.x, d.y);
    ctx.stroke();
  };

  drawPalace(0);
  drawPalace(7);

  ctx.font = `bold ${Math.max(12, Math.floor(layout.cellSize * 0.42))}px SimSun, serif`;
  ctx.fillStyle = '#000';
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';

  const riverLeft = point(layout, 2, 4.5);
  const riverRight = point(layout, 6, 4.5);
  ctx.fillText('楚河', riverLeft.x, riverLeft.y);
  ctx.fillText('汉界', riverRight.x, riverRight.y);
}

type JunqiNodeType = 'station' | 'headquarters' | 'camp' | 'frontline' | 'mountain';

const JUNQI_BLACK_CAMPS: [number, number][] = [
  [1, 1], [1, 3], [2, 2], [3, 1], [3, 3],
];

function mirrorJunqiRow(row: number): number {
  return JUNQI_ROWS - 1 - row;
}

function getJunqiNodeType(row: number, col: number): JunqiNodeType {
  if ((row === 5 || row === 6) && (col === 1 || col === 3)) {
    return 'mountain';
  }
  if ((row === 5 || row === 6) && (col === 0 || col === 2 || col === 4)) {
    return 'frontline';
  }
  if ((row === 0 || row === 11) && (col === 1 || col === 3)) {
    return 'headquarters';
  }
  if (
    JUNQI_BLACK_CAMPS.some(([r, c]) => r === row && c === col) ||
    JUNQI_BLACK_CAMPS.some(([r, c]) => mirrorJunqiRow(r) === row && c === col)
  ) {
    return 'camp';
  }
  return 'station';
}

function getJunqiNodeLabel(type: JunqiNodeType): string {
  switch (type) {
    case 'headquarters': return '大本营';
    case 'camp': return '行营';
    case 'frontline': return '前线';
    case 'mountain': return '山界';
    default: return '兵站';
  }
}

function junqiPieceSize(layout: BoardLayout): { halfW: number; halfH: number } {
  return {
    halfW: layout.cellSize * 0.28,
    halfH: layout.cellSize * 0.15,
  };
}

function drawJunqiLine(
  ctx: CanvasRenderingContext2D,
  layout: BoardLayout,
  from: [number, number],
  to: [number, number],
  dashed: boolean,
  lineWidth: number,
) {
  const a = point(layout, from[1], from[0]);
  const b = point(layout, to[1], to[0]);
  ctx.beginPath();
  ctx.moveTo(a.x, a.y);
  ctx.lineTo(b.x, b.y);
  ctx.lineWidth = lineWidth;
  ctx.strokeStyle = dashed ? '#444' : '#222';
  if (dashed) {
    ctx.setLineDash([layout.cellSize * 0.12, layout.cellSize * 0.08]);
  } else {
    ctx.setLineDash([]);
  }
  ctx.stroke();
  ctx.setLineDash([]);
}

function drawJunqiRailways(ctx: CanvasRenderingContext2D, layout: BoardLayout) {
  const lw = Math.max(2.5, layout.cellSize * 0.07);
  const halfRails: [number, number][][] = [
    [[1, 0], [5, 0]],
    [[1, 4], [5, 4]],
    [[1, 0], [1, 4]],
    [[5, 0], [5, 4]],
    [[1, 2], [5, 2]],
  ];
  const bridgeRails: [number, number][][] = [
    [[5, 0], [6, 0]],
    [[5, 2], [6, 2]],
    [[5, 4], [6, 4]],
  ];

  [...halfRails, ...bridgeRails].forEach(([from, to]) => {
    drawJunqiLine(ctx, layout, from, to, true, lw);
  });

  halfRails.forEach(([from, to]) => {
    drawJunqiLine(
      ctx,
      layout,
      [mirrorJunqiRow(from[0]), from[1]],
      [mirrorJunqiRow(to[0]), to[1]],
      true,
      lw,
    );
  });
}

function drawJunqiRoads(ctx: CanvasRenderingContext2D, layout: BoardLayout) {
  const lw = Math.max(1, layout.cellSize * 0.035);

  const addRoad = (from: [number, number], to: [number, number]) => {
    drawJunqiLine(ctx, layout, from, to, false, lw);
    drawJunqiLine(
      ctx,
      layout,
      [mirrorJunqiRow(from[0]), from[1]],
      [mirrorJunqiRow(to[0]), to[1]],
      false,
      lw,
    );
  };

  // 公路：各半场的横纵连线
  for (let row = 0; row <= 4; row++) {
    for (let col = 0; col < 4; col++) {
      addRoad([row, col], [row, col + 1]);
    }
  }
  for (let row = 0; row < 4; row++) {
    for (let col = 0; col < JUNQI_COLS; col++) {
      addRoad([row, col], [row + 1, col]);
    }
  }

  // 行营斜线
  JUNQI_BLACK_CAMPS.forEach(([r, c]) => {
    [
      [r - 1, c - 1], [r - 1, c + 1], [r + 1, c - 1], [r + 1, c + 1],
    ].forEach(([nr, nc]) => {
      if (nr >= 0 && nr <= 4 && nc >= 0 && nc < JUNQI_COLS) {
        addRoad([r, c], [nr, nc]);
      }
    });
  });

  // 山界两侧：仅 col 0/2/4 连通河界
  [0, 2, 4].forEach((col) => {
    drawJunqiLine(ctx, layout, [4, col], [5, col], false, lw);
    drawJunqiLine(ctx, layout, [5, col], [6, col], false, lw);
    drawJunqiLine(ctx, layout, [6, col], [7, col], false, lw);
  });
}

function drawJunqiRect(
  ctx: CanvasRenderingContext2D,
  cx: number,
  cy: number,
  halfW: number,
  halfH: number,
  radius: number,
) {
  const x = cx - halfW;
  const y = cy - halfH;
  const w = halfW * 2;
  const h = halfH * 2;
  const r = Math.min(radius, halfH * 0.45, halfW * 0.2);

  ctx.beginPath();
  ctx.moveTo(x + r, y);
  ctx.lineTo(x + w - r, y);
  ctx.quadraticCurveTo(x + w, y, x + w, y + r);
  ctx.lineTo(x + w, y + h - r);
  ctx.quadraticCurveTo(x + w, y + h, x + w - r, y + h);
  ctx.lineTo(x + r, y + h);
  ctx.quadraticCurveTo(x, y + h, x, y + h - r);
  ctx.lineTo(x, y + r);
  ctx.quadraticCurveTo(x, y, x + r, y);
  ctx.closePath();
}

function drawJunqiNodeSlot(
  ctx: CanvasRenderingContext2D,
  layout: BoardLayout,
  row: number,
  col: number,
  type: JunqiNodeType,
  occupied: boolean,
) {
  const { x, y } = point(layout, col, row);
  const cs = layout.cellSize;
  ctx.strokeStyle = '#333';
  ctx.lineWidth = Math.max(1, cs * 0.04);
  ctx.fillStyle = type === 'mountain' ? 'rgba(80, 70, 50, 0.12)' : 'rgba(255, 255, 255, 0.22)';

  if (type === 'camp' || type === 'mountain') {
    const radius = type === 'mountain' ? cs * 0.26 : cs * 0.19;
    ctx.beginPath();
    ctx.arc(x, y, radius, 0, 2 * Math.PI);
    ctx.fill();
    ctx.stroke();
  } else {
    const halfW =
      type === 'headquarters' ? cs * 0.34 : type === 'frontline' ? cs * 0.3 : cs * 0.28;
    const halfH = type === 'headquarters' ? cs * 0.2 : cs * 0.16;
    drawJunqiRect(ctx, x, y, halfW, halfH, 3);
    ctx.fill();
    ctx.stroke();
  }

  if (!occupied) {
    const label = getJunqiNodeLabel(type);
    ctx.fillStyle = type === 'mountain' ? '#555' : '#666';
    ctx.font = `${Math.max(9, Math.floor(cs * 0.18))}px SimSun, serif`;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText(label, x, y);
  }
}

function drawJunqiBoard(
  ctx: CanvasRenderingContext2D,
  layout: BoardLayout,
  board: BoardState,
) {
  drawJunqiRailways(ctx, layout);
  drawJunqiRoads(ctx, layout);

  for (let row = 0; row < JUNQI_ROWS; row++) {
    for (let col = 0; col < JUNQI_COLS; col++) {
      const type = getJunqiNodeType(row, col);
      const occupied = board.pieces[`${row},${col}`] !== undefined;
      drawJunqiNodeSlot(ctx, layout, row, col, type, occupied);
    }
  }
}

function pieceHalf(layout: BoardLayout): number {
  return layout.pieceRadius * 0.92;
}

function drawJunqiPieceRect(
  ctx: CanvasRenderingContext2D,
  layout: BoardLayout,
  x: number,
  y: number,
  fillStyle: CanvasGradient | string,
  strokeStyle: string,
  strokeWidth: number,
) {
  const { halfW, halfH } = junqiPieceSize(layout);
  ctx.fillStyle = fillStyle;
  drawJunqiRect(ctx, x, y, halfW, halfH, 3);
  ctx.fill();
  ctx.strokeStyle = strokeStyle;
  ctx.lineWidth = strokeWidth;
  ctx.stroke();
}

function drawLegalMoves(
  ctx: CanvasRenderingContext2D,
  layout: BoardLayout,
  moves: Position[],
  gameType: GameType,
) {
  ctx.fillStyle = 'rgba(0, 255, 0, 0.3)';
  const half = Math.max(5, Math.floor(layout.cellSize * (gameType === 'junqi' ? 0.18 : 0.22)));
  moves.forEach((pos) => {
    const { x, y } = point(layout, pos.col, pos.row);
    if (gameType === 'junqi') {
      const { halfW, halfH } = junqiPieceSize(layout);
      drawJunqiRect(ctx, x, y, halfW * 0.65, halfH * 0.65, 2);
      ctx.fill();
    } else {
      ctx.beginPath();
      ctx.arc(x, y, half, 0, 2 * Math.PI);
      ctx.fill();
    }
  });
}

function drawSelectedPiece(
  ctx: CanvasRenderingContext2D,
  layout: BoardLayout,
  pos: Position,
  gameType: GameType,
) {
  const { x, y } = point(layout, pos.col, pos.row);
  ctx.strokeStyle = '#ff0';
  ctx.lineWidth = 2.5;
  if (gameType === 'junqi') {
    const { halfW, halfH } = junqiPieceSize(layout);
    drawJunqiRect(ctx, x, y, halfW + 3, halfH + 3, 3);
    ctx.stroke();
  } else {
    ctx.beginPath();
    ctx.arc(x, y, layout.pieceRadius + 4, 0, 2 * Math.PI);
    ctx.stroke();
  }
}

/** 暗子棋背：军棋为方块，象棋为圆棋 */
function drawFaceDownPiece(
  ctx: CanvasRenderingContext2D,
  layout: BoardLayout,
  x: number,
  y: number,
  gameType: GameType,
) {
  if (gameType === 'junqi') {
    const { halfW, halfH } = junqiPieceSize(layout);
    const grad = ctx.createLinearGradient(x - halfW, y - halfH, x + halfW, y + halfH);
    grad.addColorStop(0, '#dcc08a');
    grad.addColorStop(0.45, '#b8955a');
    grad.addColorStop(1, '#8a6a38');
    drawJunqiPieceRect(ctx, layout, x, y, grad, '#6b5228', Math.max(1.5, halfH * 0.12));
    return;
  }

  const r = layout.pieceRadius;
  const grad = ctx.createRadialGradient(x - r * 0.25, y - r * 0.3, r * 0.15, x, y, r);
  grad.addColorStop(0, '#d4b483');
  grad.addColorStop(0.55, '#b8955a');
  grad.addColorStop(1, '#8a6a38');
  ctx.fillStyle = grad;
  ctx.beginPath();
  ctx.arc(x, y, r, 0, 2 * Math.PI);
  ctx.fill();
  ctx.strokeStyle = '#6b5228';
  ctx.lineWidth = Math.max(1.5, r * 0.08);
  ctx.stroke();
}

function drawFaceUpCirclePiece(
  ctx: CanvasRenderingContext2D,
  layout: BoardLayout,
  x: number,
  y: number,
  player: string,
  label: string,
) {
  ctx.fillStyle = player === 'Red' ? '#ff6b6b' : '#4a4a4a';
  ctx.beginPath();
  ctx.arc(x, y, layout.pieceRadius, 0, 2 * Math.PI);
  ctx.fill();

  ctx.strokeStyle = player === 'Red' ? '#c92a2a' : '#000';
  ctx.lineWidth = 2;
  ctx.stroke();

  ctx.fillStyle = '#fff';
  ctx.font = `bold ${Math.max(10, Math.floor(layout.cellSize * 0.34))}px SimSun, serif`;
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  ctx.fillText(label, x, y);
}

function drawFaceUpSquarePiece(
  ctx: CanvasRenderingContext2D,
  layout: BoardLayout,
  x: number,
  y: number,
  player: string,
  label: string,
) {
  const { halfW, halfH } = junqiPieceSize(layout);
  const isRed = player === 'Red';

  const grad = ctx.createLinearGradient(x - halfW, y - halfH, x + halfW, y + halfH);
  if (isRed) {
    grad.addColorStop(0, '#ff8787');
    grad.addColorStop(0.5, '#f03e3e');
    grad.addColorStop(1, '#c92a2a');
  } else {
    grad.addColorStop(0, '#6b6b6b');
    grad.addColorStop(0.5, '#3d3d3d');
    grad.addColorStop(1, '#1a1a1a');
  }
  drawJunqiPieceRect(
    ctx,
    layout,
    x,
    y,
    grad,
    isRed ? '#862e2e' : '#000',
    Math.max(1.5, halfH * 0.1),
  );

  ctx.fillStyle = '#fff';
  ctx.font = `bold ${Math.max(10, Math.floor(layout.cellSize * 0.22))}px SimSun, serif`;
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  ctx.fillText(label, x, y);
}

function drawPieces(
  ctx: CanvasRenderingContext2D,
  layout: BoardLayout,
  board: BoardState,
  gameType: GameType,
) {
  Object.entries(board.pieces).forEach(([key, piece]) => {
    const [row, col] = key.split(',').map(Number);
    const { x, y } = point(layout, col, row);

    if (piece.face_up === false) {
      drawFaceDownPiece(ctx, layout, x, y, gameType);
      return;
    }

    const player = piece.player ?? 'Red';
    const label = getPieceText(piece);
    if (gameType === 'junqi') {
      drawFaceUpSquarePiece(ctx, layout, x, y, player, label);
    } else {
      drawFaceUpCirclePiece(ctx, layout, x, y, player, label);
    }
  });
}

function getPieceText(piece: { piece_type?: PieceType; player?: string }): string {
  if (!piece.piece_type) return '?';
  if ('Xiangqi' in piece.piece_type) {
    const xiangqiPiece = piece.piece_type.Xiangqi;
    const isRed = piece.player === 'Red';
    switch (xiangqiPiece) {
      case 'General': return isRed ? '帅' : '将';
      case 'Advisor': return '士';
      case 'Elephant': return isRed ? '相' : '象';
      case 'Horse': return '马';
      case 'Chariot': return '车';
      case 'Cannon': return '炮';
      case 'Soldier': return isRed ? '兵' : '卒';
      default: return '?';
    }
  }
  if ('Junqi' in piece.piece_type) {
    switch (piece.piece_type.Junqi) {
      case 'Flag': return '旗';
      case 'Landmine': return '雷';
      case 'Bomb': return '炸';
      case 'Commander': return '司';
      case 'General': return '军';
      case 'Major': return '师';
      case 'Colonel': return '旅';
      case 'Captain': return '团';
      case 'Battalion': return '营';
      case 'Company': return '连';
      case 'Platoon': return '排';
      case 'Engineer': return '工';
      default: return '?';
    }
  }
  return '?';
}

export default BoardRenderer;
