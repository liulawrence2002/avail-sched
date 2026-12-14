import { forwardRef, InputHTMLAttributes, useId } from 'react';

interface InputProps extends InputHTMLAttributes<HTMLInputElement> {
  label?: string;
  error?: string;
  hint?: string;
}

const Input = forwardRef<HTMLInputElement, InputProps>(function Input(
  { label, id, type = 'text', placeholder, value, onChange, onBlur, error, hint, disabled = false, required = false, className = '', 'aria-label': ariaLabel, ...props },
  ref
) {
  const generatedId = useId();
  const inputId = id || generatedId;
  const errorId = error ? `${inputId}-error` : undefined;
  const hintId = hint ? `${inputId}-hint` : undefined;

  return (
    <div className={`flex flex-col gap-1.5 ${className}`}>
      {label && (
        <label htmlFor={inputId} className="text-sm font-medium text-cream-muted">
          {label}
          {required && <span className="text-crimson ml-1" aria-hidden="true">*</span>}
        </label>
      )}
      <input
        ref={ref}
        id={inputId}
        type={type}
        value={value}
        onChange={onChange}
        onBlur={onBlur}
        disabled={disabled}
        required={required}
        placeholder={placeholder}
        aria-label={label ? ariaLabel : ariaLabel || placeholder}
        aria-invalid={!!error}
        aria-describedby={errorId || hintId || undefined}
        className="field disabled:opacity-50 disabled:cursor-not-allowed"
        {...props}
      />
      {hint && !error && <p id={hintId} className="text-xs text-silver-dim">{hint}</p>}
      {error && (
        <p id={errorId} className="text-xs text-crimson flex items-center gap-1">
          <svg className="h-3.5 w-3.5 flex-shrink-0" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2} aria-hidden="true">
            <path strokeLinecap="round" strokeLinejoin="round" d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
          </svg>
          {error}
        </p>
      )}
    </div>
  );
});

export default Input;
