interface Props {
  checked: boolean;
  onChange: (value: boolean) => void;
  label: string;
}

export default function Switch({ checked, onChange, label }: Props) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      onClick={() => onChange(!checked)}
      className={`relative h-5 w-9 shrink-0 rounded-full transition-[background-color,box-shadow] duration-[var(--dur-ui)] ${
        checked ? "bg-accent" : "bg-sunken shadow-[inset_0_0_0_1px_var(--line-3)]"
      }`}
    >
      <span
        className={`absolute top-[3px] left-[3px] size-[14px] rounded-full transition-[transform,background-color] duration-[var(--dur-move)] ease-settle ${
          checked ? "translate-x-4 bg-accent-ink" : "bg-text-2"
        }`}
      />
    </button>
  );
}
