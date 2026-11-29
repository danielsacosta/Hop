import { BibliotecaVista } from './BibliotecaVista';
import { useBiblioteca } from './useBiblioteca';

export function Biblioteca() {
  const { estado, alEvento } = useBiblioteca();
  return <BibliotecaVista estado={estado} alEvento={alEvento} />;
}
