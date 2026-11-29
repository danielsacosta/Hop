import { DetalleVista } from './DetalleVista';
import { useDetalle } from './useDetalle';

export function Detalle() {
  const { estado, alEvento } = useDetalle();
  return <DetalleVista estado={estado} alEvento={alEvento} />;
}
