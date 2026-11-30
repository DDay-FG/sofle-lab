import type { KeyPos } from "../lib/sofleLayout";

const U = 56;
const PAD = 2.5;

interface Props {
  pos: KeyPos;
  legend: string;
  title: string;
  selected: boolean;
  onClick: () => void;
}

export default function KeyCap({ pos, legend, title, selected, onClick }: Props) {
  const x = pos.x * U + PAD;
  const y = pos.y * U + PAD;
  const w = pos.w * U - PAD * 2;
  const h = pos.h * U - PAD * 2;
  const cx = x + w / 2;
  const cy = y + h / 2;
  const fontSize = legend.length > 6 ? 9 : legend.length > 3 ? 10 : 12;

  return (
    <g
      transform={pos.r ? `rotate(${pos.r} ${cx} ${cy})` : undefined}
      onClick={onClick}
      className={selected ? "keyCap selected" : "keyCap"}
    >
      <title>{title}</title>
      {pos.round ? (
        <circle cx={cx} cy={cy} r={w / 2} />
      ) : (
        <rect x={x} y={y} width={w} height={h} rx={7} />
      )}
      <text x={cx} y={cy + fontSize / 3} textAnchor="middle" fontSize={fontSize}>
        {legend}
      </text>
    </g>
  );
}
