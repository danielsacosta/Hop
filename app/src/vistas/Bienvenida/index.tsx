import { BienvenidaVista } from './BienvenidaVista';
import { useBienvenida } from './useBienvenida';

export function Bienvenida() {
  const { estado, alEvento } = useBienvenida();
  return <BienvenidaVista estado={estado} alEvento={alEvento} />;
}
