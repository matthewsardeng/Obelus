export interface ObelusMarkProps {
  size?: number;
  className?: string;
}

/** Brand mark (`04. Twin Leaves`) rendered in `currentColor`. */
export function ObelusMark({ size = 22, className }: ObelusMarkProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 32 32"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      className={className}
      aria-hidden="true"
    >
      <rect x="10.5" y="4" width="16.5" height="20" rx="3.4" fill="currentColor" fillOpacity="0.30" />
      <path
        fillRule="evenodd"
        clipRule="evenodd"
        d="M8.4 8H17.3C17.1 8.5 17 9 17 9.6C17 12.64 19.46 15.1 22.5 15.1V24.6C22.5 26.48 20.98 28 19.1 28H8.4C6.52 28 5 26.48 5 24.6V11.4C5 9.52 6.52 8 8.4 8Z"
        fill="currentColor"
      />
      <polygon points="22.8,5.6 26.6,9.4 22.8,13.2 19,9.4" fill="currentColor" />
    </svg>
  );
}
