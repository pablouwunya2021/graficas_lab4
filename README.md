![Uploading image.png…]()
cat > README.md << 'EOF'
# 🚀 Renderizador de Modelo OBJ en Rust

Este proyecto carga y dibuja un modelo `.obj` (una nave espacial) usando **Rust** y **SDL2**.  
El programa recorre las caras del modelo y pinta los triángulos en pantalla con una función personalizada.

---

## 🕹️ Controles
- ← / → : Rotar la cámara  
- ↑ / ↓ : Mover la vista  
- W / S : Acercar o alejar  
- ESC : Salir  

---

## ▶️ Cómo usar
1. Coloca tu archivo `.obj` en la carpeta `assets/`  
2. Compila y ejecuta:
   ```bash
   cargo run
