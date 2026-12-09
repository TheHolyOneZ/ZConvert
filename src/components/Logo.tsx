interface Props {
  size?: number;
  className?: string;
}

export default function Logo({ size = 16, className }: Props) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 20 20"
      fill="none"
      stroke="currentColor"
      strokeWidth={2.2}
      strokeLinecap="square"
      strokeLinejoin="miter"
      className={className}
      aria-hidden
    >
      <path d="M3 4.5H15M12.4 1.9L15.2 4.5L12.4 7.1M14.6 4.6L4.6 15.4M3.6 15.5H16M13.4 12.9L16.2 15.5L13.4 18.1" />
    </svg>
  );
}
