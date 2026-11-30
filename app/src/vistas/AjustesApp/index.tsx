import { AjustesAppVista } from './AjustesAppVista';
import { useAjustesApp } from './useAjustesApp';

export function AjustesApp() {
  const { estado, alEvento } = useAjustesApp();
  return <AjustesAppVista estado={estado} alEvento={alEvento} />;
}
