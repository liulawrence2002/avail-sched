import { ReactNode, HTMLAttributes } from 'react';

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
  onClick,
  role,
  tabIndex,
  'aria-label': ariaLabel,
  ...props
}: CardProps) {
  const paddingStyles = {
    none: '',
    sm: 'p-3',
    md: 'p-4',
    lg: 'p-5',
    xl: 'p-6',
  };

  const borderStyles: Record<string, string> = {
    none: 'border-transparent',
    default: 'border-white/[0.08]',
    strong: 'border-white/[0.12]',
    gold: 'border-gold/20',
    subtle: 'border-white/[0.06]',
    emerald: 'border-emerald/20',
  };

  const hoverStyles = hover
    ? 'hover:border-white/[0.14] hover:bg-[rgba(24,24,28,0.85)] transition-colors duration-150 cursor-pointer'
    : '';

  return (
    <div
      className={`glass-card ${borderStyles[border] || borderStyles.default} ${paddingStyles[padding]} ${hoverStyles} ${className}`}
      onClick={onClick}
      role={role}
      tabIndex={tabIndex}
      aria-label={ariaLabel}
      {...props}
    >
      {children}
    </div>
  );
}
