Based on the "Fitness & Gym App" design system recommendations from `ui-ux-pro-max`, I will refactor the UI of the frpc web interface to be more energetic and bold.

### 1. Update Typography (Athletic & Condensed)
Switch to **Barlow Condensed** for headings (impactful, athletic) and **Barlow** for body text. This gives a sporty, high-energy feel suitable for a "Fitness" style, even for a technical tool (interpreting "active" status as "fitness").

- **Action**: Update `src/assets/base.css`
  - Import Google Fonts (Barlow Condensed + Barlow).
  - Update `--font-display` and headings to use `Barlow Condensed`.

### 2. Energetic Color Palette
Adopt a "High Energy" palette with bold reds and greens, typical of fitness apps (tracking active/inactive states).

- **Colors**:
  - Primary: `#DC2626` (Bold Red - energetic, intense)
  - Secondary: `#F87171` (Lighter Red)
  - CTA/Success: `#16A34A` (Vibrant Green - "Go", "Active")
  - Background: `#FEF2F2` (Very light red/warm grey)
  - Text: `#1F2937` (Dark Grey)

- **Action**: Update `src/assets/base.css`
  - Replace existing purple/blue gradients with Red/Green/White themes.
  - Update `--app-bg-color` to a more dynamic, lighter warm background.

### 3. "Block-based" Layout & Effects
Move from "Glassmorphism" to a "Vibrant & Block-based" style. This means solid colors, high contrast, and geometric shapes rather than blurred transparency.

- **Action**: Update `src/assets/base.css` & Components
  - Reduce `backdrop-filter` usage in favor of solid backgrounds with strong shadows (`box-shadow`).
  - Increase gaps and padding for a "large section" feel.
  - Make hover states "bold" (color shifts) rather than subtle glows.

### 4. Component Refactoring
- **Action**: Update `src/components/Overview.vue`
  - Refactor stats cards to be "Blocky" and bold.
  - Use the new bold typography for numbers.
  - Change status indicators to be larger and more prominent.

- **Action**: Update `src/App.vue`
  - Update Sidebar to fit the new block style (less glass, more solid).

This plan transforms the delicate "Glassmorphism" into a bold, "Fitness"-inspired interface that emphasizes activity and status with high contrast.