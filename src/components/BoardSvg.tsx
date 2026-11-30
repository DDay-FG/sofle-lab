import type { Layer } from "../lib/ipc";
import { positions, BOARD_W, BOARD_H } from "../lib/sofleLayout";
import { legendFor } from "../lib/legends";
import KeyCap from "./KeyCap";

const U = 56;

interface Props {
  layer: Layer;
  layers: Layer[];
  selectedIndex: number | null;
  onSelect: (index: number) => void;
}

export default function BoardSvg({ layer, layers, selectedIndex, onSelect }: Props) {
  return (
    <svg
      viewBox={`0 0 ${BOARD_W * U} ${BOARD_H * U}`}
      width="100%"
      role="img"
      aria-label={`Layer ${layer.displayName}`}
      className="boardSvg"
    >
      {layer.bindings.map((b) => {
        const pos = positions[b.index];
        if (!pos) return null;
        return (
          <KeyCap
            key={b.index}
            pos={pos}
            legend={legendFor(b, layers)}
            title={b.text}
            selected={selectedIndex === b.index}
            onClick={() => onSelect(b.index)}
          />
        );
      })}
    </svg>
  );
}
