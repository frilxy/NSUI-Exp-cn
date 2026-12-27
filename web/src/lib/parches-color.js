// Parches de fans que pasan juegos de Game Boy en blanco y negro a color. Solo enlaces: el parche
// se descarga en la página de su autor. Lista: ConsoleMods Wiki y romhacking.net.
const R = 'https://www.romhacking.net/';
const LISTA = [
  ['Alleyway DX', 'hacks/6510/', 'Alleyway'],
  ['Amazing Penguin DX', 'hacks/6797/', 'Amazing Penguin'],
  ['Asteroids LDX', 'hacks/8484/', 'Asteroids'],
  ['Bomb Jack DX', 'hacks/6781/', 'Bomb Jack'],
  ['Bugs Bunny Crazy Castle 2 DX', 'hacks/944/', 'The Bugs Bunny Crazy Castle II', 'The Bugs Bunny Crazy Castle 2', 'Bugs Bunny Crazy Castle II'],
  ['BurgerTime Deluxe EX', 'hacks/8478/', 'BurgerTime Deluxe'],
  ['Castlevania: The Adventure DX', 'hacks/7604/', 'Castlevania The Adventure', 'Dracula Densetsu'],
  ['Donkey Kong Land: New Colors Mode', 'hacks/6076/', 'Donkey Kong Land'],
  ['Donkey Kong Land 2: Game Boy Color Edition', 'hacks/6866/', 'Donkey Kong Land 2'],
  ['Donkey Kong Land III (color)', 'translations/1757/', 'Donkey Kong Land III'],
  ['Dr. Mario DX', 'hacks/5281/', 'Dr. Mario'],
  ['DuckTales DX', 'hacks/10510/', 'DuckTales'],
  ['Faceball 2000 DX', 'hacks/6107/', 'Faceball 2000'],
  ['Final Fantasy Adventure (color)', 'hacks/8673/', 'Final Fantasy Adventure'],
  ['Galaga & Galaxian DX', 'hacks/6541/', 'Arcade Classic No. 3 Galaga & Galaxian', 'Galaga & Galaxian'],
  ['King James Bible DX', 'hacks/6708/', 'King James Bible For Use on Game Boy', 'King James Bible'],
  ["Kirby's Dream Land DX", 'hacks/5213/', "Kirby's Dream Land"],
  ["Kirby's Dream Land 2 DX", 'hacks/7724/', "Kirby's Dream Land 2"],
  ["Kirby's Pinball Land DX", 'hacks/6079/', "Kirby's Pinball Land"],
  ["Mega Man World: Dr. Wily's Revenge GBC", 'hacks/7492/', "Mega Man Dr. Wily's Revenge", 'Rockman World'],
  ['Mega Man World 2 GBC', 'hacks/8688/', 'Mega Man II', 'Rockman World 2'],
  ['Mega Man World 4 LDX', 'hacks/7789/', 'Mega Man IV', 'Rockman World 4'],
  ['Mega Man World 5 DX', 'hacks/7413/', 'Mega Man V', 'Rockman World 5'],
  ['Metroid II (color)', 'hacks/4388/', 'Metroid II Return of Samus'],
  ['Pokémon Red Full Color', 'hacks/1385/', 'Pokemon Red Version', 'Pokemon Red'],
  ['Revenge of the Gator Gold', 'hacks/7480/', "Revenge of the 'Gator", 'Pinball Revenge of the Gator'],
  ["Snoopy's Magic Show DX", 'hacks/6657/', "Snoopy's Magic Show"],
  ["Spanky's Quest DX", 'hacks/8297/', "Spanky's Quest"],
  ['Super Mario Land DX', 'hacks/4477/', 'Super Mario Land'],
  ['Super Mario Land 2 DX', 'hacks/3784/', 'Super Mario Land 2 6 Golden Coins', 'Super Mario Land 2'],
  ['Wario Land: Super Mario Land 3 DX', 'hacks/6683/', 'Wario Land Super Mario Land 3'],
  ['Yoshi LDX', 'hacks/7587/', 'Yoshi'],
];
const plano = (s) => {
  let x = s.normalize('NFD').replace(/\([^)]*\)|\[[^\]]*\]/g, ' ').replace(/\.[a-z0-9]{2,3}$/i, '');
  // «Bugs Bunny Crazy Castle II, The» → «The Bugs…»
  x = x.replace(/^(.*?), The\b/, 'The $1');
  return x.toLowerCase().replace(/[^a-z0-9]/g, '');
};
const INDICE = new Map(LISTA.flatMap(([nombre, ruta, ...juegos]) => juegos.map((j) => [plano(j), { nombre, url: R + ruta }])));

/** Parche a color conocido para un juego, buscando por sus posibles nombres. */
export function parcheDeColor(...nombres) {
  for (const n of nombres) {
    const p = n && INDICE.get(plano(n));
    if (p) return p;
  }
  return null;
}
