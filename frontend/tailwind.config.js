/** @type {import('tailwindcss').Config} */
export default {
  content: ['./index.html', './src/**/*.{js,ts,jsx,tsx}'],
  theme: {
    extend: {
      colors: {
        // Warm neutral scale. Every surface is a step on one ramp from
        // near-black to cream, so nothing fights the gold.
        void: '#0B0A08',
        ink: '#12110E',
        charcoal: '#1A1815',
        'charcoal-light': '#24211C',

        // The action accent. Gold is reserved for the one primary action
        // on a screen (plus the brand wordmark); it is never decoration.
        gold: {
          DEFAULT: '#D3B25F',
          bright: '#E6CA86',
          muted: '#B99A4E',
          dark: '#8A7136',
          dim: '#4C4022',
        },

        // Availability semantics. Tints stay dark; text variants below
        // are tuned to pass AA on void.
        emerald: {
          DEFAULT: '#24503B',
          bright: '#2F6A4C',
          muted: '#4E8F6C',
          dark: '#163327',
        },
        ruby: {
          DEFAULT: '#5E1F2B',
          bright: '#7A2836',
          muted: '#A64B57',
          dark: '#3D141C',
        },
        sapphire: {
          DEFAULT: '#1E3448',
          bright: '#8FB0CE',
          dark: '#142433',
        },

        // Text ramp. silver-dim is 5.1:1 on void and 4.5:1 on charcoal.
        cream: '#F2EDE1',
        'cream-muted': '#CFC8B8',
        silver: '#A6A196',
        'silver-dim': '#85827A',

        // Hairlines, so borders are one decision instead of an opacity
        // guess at every call site.
        line: 'rgba(242, 237, 225, 0.08)',
        'line-strong': 'rgba(242, 237, 225, 0.16)',

        // Utility
        jade: '#7FB79A',
        crimson: '#E08A8A',
      },
      fontFamily: {
        display: ['"Playfair Display"', 'Georgia', 'serif'],
        body: ['"Inter"', 'system-ui', 'sans-serif'],
        mono: ['ui-monospace', 'SFMono-Regular', 'Menlo', 'Consolas', 'monospace'],
      },
      boxShadow: {
        // Solid-surface depth: a 1px top highlight and a restrained drop.
        product: 'inset 0 1px 0 0 rgba(242,237,225,0.04), 0 1px 2px rgba(0,0,0,0.5)',
        'product-hover': 'inset 0 1px 0 0 rgba(242,237,225,0.06), 0 10px 28px -14px rgba(0,0,0,0.75)',
        raised: 'inset 0 1px 0 0 rgba(242,237,225,0.05), 0 18px 48px -24px rgba(0,0,0,0.85)',
      },
      borderRadius: {
        // Tighter scale: tooling, not pillows.
        sm: '4px',
        DEFAULT: '6px',
        md: '8px',
        lg: '10px',
        xl: '12px',
        '2xl': '16px',
        '3xl': '20px',
      },
      keyframes: {
        'fade-up': {
          from: { opacity: '0', transform: 'translateY(8px)' },
          to: { opacity: '1', transform: 'translateY(0)' },
        },
        float: {
          '0%, 100%': { transform: 'translateY(0)' },
          '50%': { transform: 'translateY(-4px)' },
        },
        shimmer: {
          to: { backgroundPosition: '-200% center' },
        },
      },
      animation: {
        'pulse-slow': 'pulse 5s ease-in-out infinite',
        'fade-up': 'fade-up 0.45s ease-out both',
        float: 'float 5s ease-in-out infinite',
        shimmer: 'shimmer 2.4s linear infinite',
      },
    },
  },
  plugins: [],
};
