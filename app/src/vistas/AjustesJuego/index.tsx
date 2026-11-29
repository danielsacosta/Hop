import { AjustesJuegoVista } from './AjustesJuegoVista';
import { useAjustesJuego } from './useAjustesJuego';

export function AjustesJuego() {
  const { estado, alEvento } = useAjustesJuego();
  return <AjustesJuegoVista estado={estado} alEvento={alEvento} />;
}
