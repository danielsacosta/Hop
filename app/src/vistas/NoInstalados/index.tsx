import { NoInstaladosVista } from './NoInstaladosVista';
import { useNoInstalados } from './useNoInstalados';

export function NoInstalados() {
  const { estado, alEvento } = useNoInstalados();
  return <NoInstaladosVista estado={estado} alEvento={alEvento} />;
}
