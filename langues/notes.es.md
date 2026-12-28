# Cambios

Las mismas versiones y los mismos puntos que CHANGEMENTS.md, en el mismo orden. Una prueba detiene la compilación si falta alguno.

## Version 1.4.0

### ✨ Novedades
- **Inglés y español** : Calco habla francés, inglés y español. Sigue el idioma de Windows, o eliges uno en los ajustes.
- **Notas de actualización** : después de una actualización, una ventana pequeña muestra lo que ha cambiado. Aparece una sola vez por versión.
- **Historial de actualizaciones** : todas las versiones de Calco se leen en los ajustes, incluso sin Internet.

### 🔧 Mejoras
- **Números de cada país** : los separadores de decimales y de miles siguen tu idioma y tu región de Windows.
- **Desplazamiento con el teclado** : las flechas, Re Pág, Av Pág, Inicio y Fin desplazan los paneles.
- **Pegado más seguro** : Calco lee los miles a la francesa y a la inglesa, e ignora el texto alrededor del número.

### 🐛 Corrección de errores
- **Copia de un cálculo imposible** : Calco copiaba 0. Ahora muestra el error y conserva tu portapapeles.
- **Pegado de números muy grandes** : 1,5E21 perdía su exponente y daba un número falso.
- **Pegado de una moneda** : pegar 100 EUR añadía una raíz.
- **Pegado de un número negativo** : después de un resultado, se restaba en lugar de sustituirlo.
- **Potencias muy pequeñas** : 10^−400 mostraba «Número demasiado grande». El resultado es 0.

## Version 1.3.0

### ✨ Novedades
- **Instalador propio** : diseñado y escrito para Calco, se abre e instala en menos de un segundo.
- **Ajustes** : el botón junto a la chincheta, o la tecla S, ajusta el tema, las animaciones y las actualizaciones.
- **Seguir a Windows** : Calco cambia entre claro y oscuro con Windows.

### 🔧 Mejoras
- **Actualización más clara** : las novedades y el progreso de la descarga se muestran en Calco.
- **Historial conservado** : tus cálculos siguen ahí durante una actualización.

### ⚡ Rendimiento
- **Menos procesador** : Calco solo vuelve a dibujar lo que cambia y duerme el resto del tiempo.
- **Menos memoria privada** : Calco usa menos, sin obligar a Windows a vaciarla.

### 🎨 Interfaz
- **Diez temas nuevos** : Negro OLED, Blanco puro, Nord, Sakura, Bosque, Océano, Atardecer, Violeta neón, LCD retro y Café.

## Version 1.2.0

### 🔧 Mejoras
- **Nuevo instalador** : sigue funcionando sin permisos de administrador.
- **Herramientas de Microsoft** : Calco se compila con ellas, y cada programa tiene una ficha de identidad completa.

### 🎨 Interfaz
- **Ocho temas** : Petróleo, Noche, Cereza, Maquis, Carbón, Arena, Escarcha y Lila. El botón está arriba a la izquierda, o pulsa T.
- **Nuevas animaciones** : aparición del teclado, onda en la tecla pulsada, cifras que se deslizan, ola tras el signo igual, sacudida en caso de error.
- **Ajuste de Windows respetado** : si desactivas las animaciones en Windows, Calco también las desactiva.

## Version 1.1.0

### ✨ Novedades
- **Primera versión pública** : una calculadora de Windows ligera, sin Electron ni WebView.
- **Resultado en directo** : aparece mientras escribes.
- **Cálculos completos** : prioridades, paréntesis, porcentajes, raíz, cuadrado, potencia y pi.
- **Cálculo decimal exacto** : 0,1 + 0,2 da 0,3.
- **Historial** : los últimos 50 cálculos, para retomarlos con un clic.
- **Chincheta** : mantiene Calco por encima de las demás ventanas.
- **Todo con el teclado** : copiar, pegar y todos los cálculos.
- **Actualización automática** : aparece un botón cuando hay una nueva versión lista.
- **Instalador en un clic** : funciona sin permisos de administrador.
