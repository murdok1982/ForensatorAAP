/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{js,ts,jsx,tsx}"],
  theme: {
    extend: {
      colors: {
        base: "#0a0e1a",
        surface: "#131825",
        elevated: "#1a2035",
        border: "#2a3148",
        primary: {
          DEFAULT: "#06a7ef",
          hover: "#0590d0",
          muted: "rgba(6, 167, 239, 0.1)",
        },
        success: {
          DEFAULT: "#12b76a",
          muted: "rgba(18, 183, 106, 0.1)",
        },
        warning: {
          DEFAULT: "#f79009",
          muted: "rgba(247, 144, 9, 0.1)",
        },
        error: {
          DEFAULT: "#f04438",
          muted: "rgba(240, 68, 56, 0.1)",
        },
        info: {
          DEFAULT: "#2e90fa",
          muted: "rgba(46, 144, 250, 0.1)",
        },
        text: {
          primary: "#e4e7ec",
          secondary: "#98a2b3",
          muted: "#667085",
        },
      },
      fontFamily: {
        sans: ["Inter", "system-ui", "sans-serif"],
        mono: ["JetBrains Mono", "Fira Code", "monospace"],
      },
      fontSize: {
        caption: ["12px", { lineHeight: "16px" }],
        body: ["14px", { lineHeight: "20px" }],
        "small-heading": ["16px", { lineHeight: "24px" }],
        heading: ["20px", { lineHeight: "28px" }],
        title: ["28px", { lineHeight: "36px" }],
      },
      spacing: {
        0.5: "2px",
        1: "4px",
        1.5: "6px",
        2: "8px",
        2.5: "10px",
        3: "12px",
        3.5: "14px",
        4: "16px",
        5: "20px",
        6: "24px",
        8: "32px",
        10: "40px",
        12: "48px",
        16: "64px",
      },
      borderRadius: {
        DEFAULT: "6px",
        sm: "4px",
        md: "6px",
        lg: "8px",
        xl: "12px",
      },
      animation: {
        "pulse-slow": "pulse 3s cubic-bezier(0.4, 0, 0.6, 1) infinite",
        "fade-in": "fadeIn 150ms ease-in-out",
        "slide-in": "slideIn 200ms ease-out",
      },
      keyframes: {
        fadeIn: {
          "0%": { opacity: "0" },
          "100%": { opacity: "1" },
        },
        slideIn: {
          "0%": { transform: "translateY(-4px)", opacity: "0" },
          "100%": { transform: "translateY(0)", opacity: "1" },
        },
      },
    },
  },
  plugins: [],
};
