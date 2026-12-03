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

/** Icono de tablones de madera cepillada */
export function IconPlank() {
  return (
    <svg viewBox="0 0 24 24" className="w-4 h-4 shrink-0" aria-hidden="true">
      <rect x="3" y="6" width="18" height="5" rx="1" fill="#d49e5e" stroke="#141818" strokeWidth="1.4" />
      <rect x="3" y="13" width="18" height="5" rx="1" fill="#bd864a" stroke="#141818" strokeWidth="1.4" />
      <path d="M6 8.5 H14 M9 15.5 H18" stroke="#7d5027" strokeWidth="1.3" strokeLinecap="round" />
    </svg>
  );
}

/** Icono de Mesa del Carpintero */
export function IconBench() {
  return (
    <svg viewBox="0 0 24 24" className="w-3.5 h-3.5 shrink-0" aria-hidden="true">
      <rect x="3" y="7" width="18" height="4.5" rx="1" fill="#d39c5d" stroke="#141818" strokeWidth="1.5" />
      <path d="M6 11.5 V20 M18 11.5 V20 M7.5 15.5 H16.5" stroke="#85562b" strokeWidth="2.4" strokeLinecap="round" />
      <path d="M7 5 L11 7" stroke="#c8d2d4" strokeWidth="1.8" strokeLinecap="round" />
    </svg>
  );
}

/** Icono de puerta de madera con herraje */
export function IconDoor() {
  return (
    <svg viewBox="0 0 24 24" className="w-3.5 h-3.5 shrink-0" aria-hidden="true">
      <rect x="6" y="3" width="12" height="18" rx="1.5" fill="#9c6334" stroke="#141818" strokeWidth="1.5" />
      <path d="M10 4 V20 M14 4 V20" stroke="#6d411f" strokeWidth="1.2" />
      <circle cx="15" cy="12" r="1.4" fill="#e5b869" stroke="#141818" strokeWidth="0.9" />
    </svg>
  );
}

/** Icono de suelo de tablones de madera */
export function IconFloor() {
  return (
    <svg viewBox="0 0 24 24" className="w-3.5 h-3.5 shrink-0" aria-hidden="true">
      <rect x="3" y="4" width="18" height="16" rx="1.5" fill="#b77f44" stroke="#141818" strokeWidth="1.5" />
      <path d="M3 9.5 H21 M3 14.5 H21 M11 4 V9.5 M14 9.5 V14.5 M9 14.5 V20" stroke="#6d4520" strokeWidth="1.3" />
    </svg>
  );
}

/** Icono de saco de semillas agrícolas */
export function IconSeeds() {
  return (
    <svg viewBox="0 0 24 24" className="w-4 h-4 shrink-0" aria-hidden="true">
      <path d="M8 7 L10 4 H14 L16 7 L18 11 C19 15 17 20 12 20 C7 20 5 15 6 11 Z" fill="#b68a58" stroke="#141818" strokeWidth="1.5" strokeLinejoin="round" />
      <path d="M8.5 8 H15.5" stroke="#6d4823" strokeWidth="1.5" strokeLinecap="round" />
      <path d="M12 10 V14 M12 12 L14.5 10.5 M12 13 L9.5 11.5" stroke="#6eb356" strokeWidth="1.6" strokeLinecap="round" />
    </svg>
  );
}

/** Icono de corona dorada del Líder de la colonia */
export function IconCrown() {
  return (
    <svg viewBox="0 0 24 24" className="w-4 h-4 shrink-0" aria-hidden="true">
      <path d="M4 17 L3 8 L8.5 12 L12 6 L15.5 12 L21 8 L20 17 Z" fill="#f0c351" stroke="#141818" strokeWidth="1.5" strokeLinejoin="round" />
      <rect x="4" y="17" width="16" height="3" rx="1" fill="#c98f2b" stroke="#141818" strokeWidth="1.3" />
      <circle cx="12" cy="13.5" r="1.2" fill="#e65a4f" />
    </svg>
  );
}

/** Icono de nodo del Árbol de Enfoque */
export function IconFocus() {
  return (
    <svg viewBox="0 0 24 24" className="w-4 h-4 shrink-0" aria-hidden="true">
      <circle cx="12" cy="6" r="2.6" fill="#e5b869" stroke="#141818" strokeWidth="1.3" />
      <circle cx="6.5" cy="17" r="2.5" fill="#8bc27a" stroke="#141818" strokeWidth="1.3" />
      <circle cx="17.5" cy="17" r="2.5" fill="#8bc27a" stroke="#141818" strokeWidth="1.3" />
      <path d="M11 8.4 L7.5 14.6 M13 8.4 L16.5 14.6 M9 17 H15" stroke="#d8caa4" strokeWidth="1.4" strokeLinecap="round" />
    </svg>
  );
}

/** Icono de trozo de carbón mineral para fundición y hornos */
export function IconCoal() {
  return (
    <svg viewBox="0 0 24 24" className="w-4 h-4 shrink-0" aria-hidden="true">
      <path d="M5 16 L6.5 8.5 L12.5 5.5 L18.5 9.5 L17.5 17.5 L10 19 Z" fill="#2b3036" stroke="#101315" strokeWidth="1.5" strokeLinejoin="round" />
      <path d="M9 10 L13 8 L15.5 11.5" fill="none" stroke="#626d78" strokeWidth="1.4" strokeLinecap="round" />
      <circle cx="14.5" cy="14.5" r="1.4" fill="#e58746" />
    </svg>
  );
}

/** Icono de ladrillos de piedra tallada */
export function IconBricks() {
  return (
    <svg viewBox="0 0 24 24" className="w-4 h-4 shrink-0" aria-hidden="true">
      <rect x="3" y="6" width="11" height="5" rx="1" fill="#a2aab0" stroke="#141818" strokeWidth="1.3" />
      <rect x="11" y="13" width="10" height="5" rx="1" fill="#848d94" stroke="#141818" strokeWidth="1.3" />
      <rect x="3" y="13" width="7" height="5" rx="1" fill="#707980" stroke="#141818" strokeWidth="1.3" />
      <rect x="15" y="6" width="6" height="5" rx="1" fill="#8f989f" stroke="#141818" strokeWidth="1.3" />
    </svg>
  );
}

/** Icono de Mesa de Cantero con bloque y cincel */
export function IconMasonBench() {
  return (
    <svg viewBox="0 0 24 24" className="w-3.5 h-3.5 shrink-0" aria-hidden="true">
      <rect x="3" y="8" width="18" height="4.5" rx="1" fill="#9da7ad" stroke="#141818" strokeWidth="1.5" />
      <path d="M6 12.5 V20 M18 12.5 V20 M7.5 16 H16.5" stroke="#687278" strokeWidth="2.4" strokeLinecap="round" />
      <path d="M8 5 L13 8" stroke="#e5b869" strokeWidth="2" strokeLinecap="round" />
    </svg>
  );
}

/** Icono de horno de ladrillos con brasa encendida */
export function IconFurnace() {
  return (
    <svg viewBox="0 0 24 24" className="w-3.5 h-3.5 shrink-0" aria-hidden="true">
      <path d="M5 20 V9 L9 4 H15 L19 9 V20 Z" fill="#8c949a" stroke="#141818" strokeWidth="1.5" strokeLinejoin="round" />
      <path d="M9 20 V14.5 C9 12.6, 15 12.6, 15 14.5 V20 Z" fill="#231815" stroke="#141818" strokeWidth="1.2" />
      <circle cx="12" cy="17.2" r="2.1" fill="#f08238" />
    </svg>
  );
}

/** Icono de estatua de piedra tallada */
export function IconStatue() {
  return (
    <svg viewBox="0 0 24 24" className="w-3.5 h-3.5 shrink-0" aria-hidden="true">
      <rect x="6" y="17" width="12" height="3.5" rx="0.8" fill="#7c858b" stroke="#141818" strokeWidth="1.3" />
      <path d="M9 17 L10 9.5 H14 L15 17 Z" fill="#a8b2b8" stroke="#141818" strokeWidth="1.3" />
      <circle cx="12" cy="6.2" r="2.6" fill="#c3ccd1" stroke="#141818" strokeWidth="1.3" />
    </svg>
  );
}

/** Icono de brote de árbol para reforestación */
export function IconSapling() {
  return (
    <svg viewBox="0 0 24 24" className="w-4 h-4 shrink-0" aria-hidden="true">
      <path d="M12 20 V11" stroke="#7d512d" strokeWidth="2.4" strokeLinecap="round" />
      <path d="M12 13 C8.5 13, 6 10.5, 6.5 7.5 C9.5 7.5, 11.5 9.5, 12 13 Z" fill="#77b85e" stroke="#141818" strokeWidth="1.3" strokeLinejoin="round" />
      <path d="M12 11.5 C12.5 8, 15 6, 18 6.5 C17.8 9.5, 15.5 11.5, 12 11.5 Z" fill="#95cf73" stroke="#141818" strokeWidth="1.3" strokeLinejoin="round" />
    </svg>
  );
}
