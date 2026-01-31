Based on the analysis of your existing project and the **UI/UX Pro Max** design system recommendations, I have prepared a plan to enrich your UI styles.

The current design uses a purple/blue glassmorphism theme. The "Vibrant & Block-based" recommendation suggests adding energetic contrast and using technical typography, which fits the `frpc` (network proxy) domain perfectly.

### 1. Upgrade Typography (Technical & Modern)
We will switch to **Fira Sans** for UI text and **Fira Code** for technical data (IPs, ports), giving the dashboard a more professional, developer-focused look.

- **Action**: Update `src/assets/base.css`
  - Import Google Fonts (Fira Sans + Fira Code).
  - Update `--font-display` and `--font-mono` variables.

### 2. Inject "Vibrant" Color Accents
Your current palette is cool (purple/blue). We will inject a **"Vibrant Orange" (#F97316)** as an accent color for Call-to-Actions (buttons) and highlights, creating a modern "Cool -> Hot" contrast as recommended.

- **Action**: Update `src/assets/base.css`
  - Add `--color-accent: #F97316`.
  - Refine `--gradient-primary` to be slightly more saturated.
  - Update `--glass-backdrop` to `blur(30px)` for a deeper, more premium glass effect.

### 3. Enhance Component Styles
We will apply these global changes to specific components to make them "pop".

- **Action**: Update `src/components/Overview.vue`
  - Use the new Orange accent for the "Refresh" button and interactions.
  - Enhance card hover states to use the accent color for glows.
  - Ensure IP addresses use the new `Fira Code` font.

- **Action**: Update `src/App.vue`
  - Update sidebar active states to use the new vibrant styling.
  - Ensure all interactive elements have `cursor-pointer` (per UX checklist).

### 4. Visual Polish
- **Action**: Verify and refine dark mode contrast for the new colors.
- **Action**: Add smooth scrolling globally.

This plan respects your existing structure while significantly upgrading the visual quality and "feel" of the application.