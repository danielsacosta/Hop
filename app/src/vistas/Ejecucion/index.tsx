import { EjecucionVista } from './EjecucionVista';
import { useEjecucion } from './useEjecucion';

export function Ejecucion() {
  const { estado, alEvento } = useEjecucion();
  return <EjecucionVista estado={estado} alEvento={alEvento} />;
}
