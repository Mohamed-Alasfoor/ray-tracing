# Ray Tracer in Rust

This project is a simple **ray tracer** written in Rust. It renders 3D scenes into 2D images in the **PPM (P3)** format. The program supports four predefined scenes (A–D) and also allows users to build **custom scenes** from the terminal.

---

## ✨ Features

- **Geometric objects**:  
  - Sphere  
  - Cube  
  - Flat plane  
  - Cylinder  

- **Lighting**:  
  - Ambient light (global brightness)  
  - Point lights (cast shadows)  

- **Camera control**:  
  - Position (`--cam`)  
  - Look-at point (`--look`)  
  - Field of view (`--fov`)  

- **Scenes**:  
  - Scene A → Sphere only  
  - Scene B → Plane + Cube (darker ambient than Scene A)  
  - Scene C → One of each object (Sphere, Cube, Cylinder, Plane)  
  - Scene D → Same as C, but different camera angle  
  - **Custom scene** → Specify objects directly with `--sphere`, `--plane`, etc.  

- **Output control**:  
  - Resolution (`--w` and `--h`)  
  - Adjustable brightness (`--ambient`)  

---

## 🖼 Example Scenes

Generate the four required scenes at **800×600**:

```bash
cargo run --release -- --scene A --w 800 --h 600 > out_A.ppm
cargo run --release -- --scene B --w 800 --h 600 --ambient 0.10 > out_B.ppm
cargo run --release -- --scene C --w 800 --h 600 > out_C.ppm
cargo run --release -- --scene D --w 800 --h 600 > out_D.ppm
```

---

## 🔨 Creating Objects

Objects can be added in **custom mode** using simple flags. Each one uses safe default size, color, and position.

- Add a **sphere**:
  ```bash
  --sphere
  ```

- Add a **cube**:
  ```bash
  --cube
  ```

- Add a **flat plane**:
  ```bash
  --plane
  ```

- Add a **cylinder**:
  ```bash
  --cylinder
  ```

You can combine multiple:
```bash
cargo run --release -- --sphere --cube --plane --cylinder --w 800 --h 600 > custom.ppm
```

A light is automatically added if none is specified, so your scene will always be visible.

---

## 💡 Changing Brightness

Brightness is controlled by the **ambient** value (`--ambient`).  
- Higher ambient → brighter shadows  
- Lower ambient → darker scene

Example:
```bash
# Bright scene (ambient = 0.20)
cargo run --release -- --scene A --ambient 0.20 > bright.ppm

# Darker scene (ambient = 0.05)
cargo run --release -- --scene A --ambient 0.05 > dark.ppm
```

---

## 📷 Moving the Camera

The camera can be adjusted with three flags:

- `--cam "x,y,z"` → Position of the camera (where your eyes are).  
- `--look "x,y,z"` → Point the camera looks at (what your eyes are focused on).  
- `--fov deg` → Field of view (zoom level).

Examples:

```bash
# Default view
cargo run --release -- --scene C > default.ppm

# Move camera position
cargo run --release -- --scene C --cam "2,2,6" --look "0,0,0" --fov 60 > moved.ppm

# Zoom in (narrow FOV)
cargo run --release -- --scene C --fov 30 > zoom_in.ppm

# Zoom out (wide FOV)
cargo run --release -- --scene C --fov 90 > wide.ppm
```

---

## 📂 Output

All renders are written as **PPM files**.  
To view them, you can:
- Open in VS Code with a PPM viewer extension, or
- Convert with ImageMagick:
  ```bash
  magick out_A.ppm out_A.png
  ```

---


