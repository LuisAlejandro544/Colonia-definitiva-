// GameIcons.tsx — Iconos vectoriales propios con estética de motor 2D para el HUD y menús.

export function EmblemSiltRaiz() {
  return (
    <svg
      viewBox="0 0 410 72"
      className="w-full max-w-[360px] h-auto"
      role="img"
      aria-label="Silt y Raíz"
    >
      {/* Emblema geométrico de brote y estrato */}
      <g transform="translate(4, 6)">
        <rect x="2" y="2" width="56" height="56" rx="8" fill="#18201e" stroke="#6f9662" strokeWidth="2.5" />
        <path d="M12 42 L24 28 L34 36 L48 20 L48 48 L12 48 Z" fill="#3a5940" />
        <path d="M12 46 L48 46" stroke="#c88438" strokeWidth="3" strokeLinecap="round" />
        <circle cx="30" cy="20" r="6" fill="#e5b869" />
        <path d="M27 20 L30 14 L33 20" fill="none" stroke="#18201e" strokeWidth="2" strokeLinecap="round" />
      </g>
      <text
        x="76"
        y="38"
        fill="#f0eadb"
        fontSize="30"
        fontWeight="800"
        fontFamily="Bricolage Grotesque, sans-serif"
        letterSpacing="1.5"
      >
        SILT &amp; RAÍZ
      </text>
      <text
        x="78"
        y="57"
        fill="#a3b59f"
        fontSize="12"
        fontWeight="600"
        fontFamily="Plus Jakarta Sans, sans-serif"
        letterSpacing="2.2"
      >
        COLONIA PROCEDURAL · VISTA CENTINELA
      </text>
    </svg>
  );
}

export function IconWood() {
  return (
    <svg viewBox="0 0 24 24" className="w-4 h-4 shrink-0" aria-hidden="true">
      <rect x="3" y="9" width="18" height="7" rx="2" fill="#8b5a36" stroke="#141818" strokeWidth="1.5" />
      <circle cx="6.5" cy="12.5" r="2.2" fill="#d4aa78" />
      <path d="M11 11 H18" stroke="#5a3820" strokeWidth="1.5" strokeLinecap="round" />
    </svg>
  );
}

export function IconStone() {
  return (
    <svg viewBox="0 0 24 24" className="w-4 h-4 shrink-0" aria-hidden="true">
      <path d="M4 17 L7 8 L14 6 L20 11 L18 18 Z" fill="#848f94" stroke="#141818" strokeWidth="1.5" strokeLinejoin="round" />
      <path d="M9 10 L14 8 L17 12" fill="none" stroke="#c8d2d4" strokeWidth="1.4" strokeLinecap="round" />
    </svg>
  );
}

export function IconBerry() {
  return (
    <svg viewBox="0 0 24 24" className="w-4 h-4 shrink-0" aria-hidden="true">
      <path d="M8 7 C11 4, 15 4, 17 7" fill="none" stroke="#6aa356" strokeWidth="2" strokeLinecap="round" />
      <circle cx="9.5" cy="13.5" r="4" fill="#cf4248" stroke="#141818" strokeWidth="1.5" />
      <circle cx="15" cy="14" r="3.8" fill="#e0584d" stroke="#141818" strokeWidth="1.5" />
      <circle cx="12.5" cy="9.5" r="3.4" fill="#c2363e" stroke="#141818" strokeWidth="1.5" />
    </svg>
  );
}

export function IconColonist() {
  return (
    <svg viewBox="0 0 24 24" className="w-4 h-4 shrink-0" aria-hidden="true">
      {/* Cabello y cabeza humana */}
      <path d="M7.5 11.5 C7.5 7.5, 16.5 7.5, 16.5 11.5 L16 9.2 L12 8 L8 9.2 Z" fill="#5c3a26" stroke="#141818" strokeWidth="1.2" strokeLinejoin="round" />
      <circle cx="12" cy="11.5" r="4" fill="#e5baa0" stroke="#141818" strokeWidth="1.4" />
      <path d="M8.2 10.2 C9.5 7.6, 14.5 7.6, 15.8 10.2 C14 9, 10 9, 8.2 10.2 Z" fill="#5c3a26" />
      <circle cx="10.6" cy="11.6" r="0.8" fill="#141818" />
      <circle cx="13.4" cy="11.6" r="0.8" fill="#141818" />
      <path d="M7 19.5 C8 16.2, 16 16.2, 17 19.5 Z" fill="#c87f32" stroke="#141818" strokeWidth="1.4" strokeLinejoin="round" />
    </svg>
  );
}

/** Icono de haz de palos atados obtenidos de arbustos */
export function IconSticks() {
  return (
    <svg viewBox="0 0 24 24" className="w-4 h-4 shrink-0" aria-hidden="true">
      <path d="M5 17 L18 6" stroke="#141818" strokeWidth="4.2" strokeLinecap="round" />
      <path d="M5 17 L18 6" stroke="#a67444" strokeWidth="2.4" strokeLinecap="round" />
      <path d="M6 8 L19 16" stroke="#141818" strokeWidth="4" strokeLinecap="round" />
      <path d="M6 8 L19 16" stroke="#c3915a" strokeWidth="2.2" strokeLinecap="round" />
      <rect x="10.2" y="9.8" width="3.6" height="4.4" rx="0.8" fill="#d8b97e" stroke="#141818" strokeWidth="1.2" />
    </svg>
  );
}
