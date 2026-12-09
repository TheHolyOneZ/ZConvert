interface Props {
  value: number;
  min: number;
  max: number;
  step: number;
  label: string;
  onChange: (value: number) => void;
  format?: (value: number) => string;
}

export default function Slider({ value, min, max, step, label, onChange, format }: Props) {
  const fill = ((value - min) / (max - min)) * 100;
  return (
    <div className="flex w-[220px] items-center gap-3">
      <input
        type="range"
        className="range flex-1"
        aria-label={label}
        min={min}
        max={max}
        step={step}
        value={value}
        style={{ "--fill": `${fill}%` } as React.CSSProperties}
        onChange={(e) => onChange(Number(e.target.value))}
      />
      <span className="mono num w-9 text-right text-sm text-text-1">{format ? format(value) : value}</span>
    </div>
  );
}
