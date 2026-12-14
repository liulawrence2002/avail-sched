import { ReactNode, HTMLAttributes, KeyboardEvent, MouseEvent } from 'react';

interface CardProps extends HTMLAttributes<HTMLDivElement> {
  children: ReactNode;
  padding?: 'none' | 'sm' | 'md' | 'lg' | 'xl';
  border?: 'none' | 'default' | 'strong' | 'gold' | 'subtle' | 'emerald';
  hover?: boolean;
  shadow?: 'stage' | 'glass';
}

export default function Card({
  children,
  className = '',
  padding = 'md',
  border = 'default',
  hover = false,
  shadow = 'stage',
  onClick,
  role,
  tabIndex,
  onKeyDown,
  'aria-label': ariaLabel,
  ...props
}: CardProps) {
  const paddingStyles = {
    none: '',
    sm: 'p-3',
    md: 'p-4',
    lg: 'p-5',
    xl: 'p-6 sm:p-8',
  };

  // `gold` is kept as a call-site-compatible alias, but maps to a neutral
  // emphasis border: gold belongs to primary actions only.
  const borderStyles: Record<string, string> = {
    none: 'border-transparent',
    default: 'border-line',
    strong: 'border-line-strong',
    gold: 'border-line-strong',
    subtle: 'border-line',
    emerald: 'border-emerald/40',
  };

  const shadowStyles = {
    stage: 'shadow-product',
    glass: 'shadow-raised',
  };

  const interactive = typeof onClick === 'function';
  const hoverStyles = hover || interactive ? 'panel-hover cursor-pointer' : '';

  const handleKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    onKeyDown?.(e);
    if (!interactive || e.target !== e.currentTarget) return;
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      onClick?.(e as unknown as MouseEvent<HTMLDivElement>);
    }
  };

  return (
    <div
      className={`panel ${borderStyles[border] || borderStyles.default} ${paddingStyles[padding]} ${shadowStyles[shadow]} ${hoverStyles} ${className}`}
      onClick={onClick}
      onKeyDown={handleKeyDown}
      role={role ?? (interactive ? 'button' : undefined)}
      tabIndex={tabIndex ?? (interactive ? 0 : undefined)}
      aria-label={ariaLabel}
      {...props}
    >
      {children}
    </div>
  );
}
