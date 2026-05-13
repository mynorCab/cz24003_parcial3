#[derive(Debug, Clone)]
struct Libro {
    isbn: u32,
    titulo: String,
}

struct Nodo {
    libro: Libro,
    ///Box<Nodo>, puntero q asigna el nodo en el heap
    /// Se usa cuando hay estructuras recursivas para evitar
    /// la recursividad infinita en la definicion del tipo.
    izquierdo: Option<Box<Nodo>>,
    derecho: Option<Box<Nodo>>,
    altura: i32,
}

impl Nodo {
    fn nuevo(libro: Libro) -> Self {
        Nodo {
            libro,
            izquierdo: None,
            derecho: None,
            altura: 1,
        }
    }
}

///as_ref(), Permite acceder al contenido de Option mediante
/// una referencia inmutable. Se usa para ver la altura del 
/// nodo sin quitarle el valor.
fn obtener_altura(nodo: &Option<Box<Nodo>>) -> i32 {
    
    nodo.as_ref().map_or(0, |n| n.altura)
}

fn actualizar_altura(nodo: &mut Nodo) {
    nodo.altura = 1 + std::cmp::max(
        obtener_altura(&nodo.izquierdo),
        obtener_altura(&nodo.derecho),
    );
}

fn obtener_balance(nodo: &Nodo) -> i32 {
    obtener_altura(&nodo.izquierdo) - obtener_altura(&nodo.derecho)
}

/// En Rust, los campos de tipo Option<Box<Nodo>> poseen los datos. 
/// Usar .take() es necesario porque transfiere la propiedad (ownership) 
/// del nodo, reemplazándolo temporalmente con None, para evita violar las 
/// reglas del borrow checker al impedir que dos punteros apunten al mismo 
/// dato simultáneamente, garantizando así la seguridad de memoria sin 
/// dejar punteros colgantes durante la reestructuración del árbol.

///.take(), Extrae el contenido en un Option dejando un None
/// en su lugar para transferir la propiedad de un sub arbol
/// de forma segura evitando dejar campos nulos o invalidos.
fn rotar_derecha(mut y: Box<Nodo>) -> Box<Nodo> {
    
    let mut x = y.izquierdo.take().expect("Hijo izquierdo ausente");
    y.izquierdo = x.derecho.take();
    actualizar_altura(&mut y);
    x.derecho = Some(y);
    actualizar_altura(&mut x);
    x
}


///Usamos .take() de nuevo para mover el sub arbol de manera segura.
fn rotar_izquierda(mut x: Box<Nodo>) -> Box<Nodo> {
    
    let mut y = x.derecho.take().expect("Hijo derecho ausente");
    x.derecho = y.izquierdo.take();
    actualizar_altura(&mut x);
    y.izquierdo = Some(x);
    actualizar_altura(&mut y);
    y
}

fn insertar(nodo_opt: Option<Box<Nodo>>, libro: Libro) -> Box<Nodo> {
    let mut nodo = match nodo_opt {
        None => return Box::new(Nodo::nuevo(libro)),
        Some(n) => n,
    };

    let isbn_nuevo = libro.isbn;

    if isbn_nuevo < nodo.libro.isbn {
        nodo.izquierdo = Some(insertar(nodo.izquierdo.take(), libro));
    } else if isbn_nuevo > nodo.libro.isbn {
        nodo.derecho = Some(insertar(nodo.derecho.take(), libro));
    } else {
        return nodo; 
    }

    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    if balance > 1 && isbn_nuevo < nodo.izquierdo.as_ref().unwrap().libro.isbn {
        return rotar_derecha(nodo);
    }
    if balance < -1 && isbn_nuevo > nodo.derecho.as_ref().unwrap().libro.isbn {
        return rotar_izquierda(nodo);
    }
    if balance > 1 && isbn_nuevo > nodo.izquierdo.as_ref().unwrap().libro.isbn {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        return rotar_derecha(nodo);
    }
    if balance < -1 && isbn_nuevo < nodo.derecho.as_ref().unwrap().libro.isbn {
        let hijo_der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(hijo_der));
        return rotar_izquierda(nodo);
    }
    nodo
}






fn obtener_minimo(nodo: &Box<Nodo>) -> &Libro {
    match &nodo.izquierdo {
        None => &nodo.libro,
        Some(izq) => obtener_minimo(izq),
    }
}

fn eliminar(nodo_opt: Option<Box<Nodo>>, isbn: u32) -> Option<Box<Nodo>> {
    let mut nodo = nodo_opt?;

    if isbn < nodo.libro.isbn {
        nodo.izquierdo = eliminar(nodo.izquierdo.take(), isbn);
    } else if isbn > nodo.libro.isbn {
        nodo.derecho = eliminar(nodo.derecho.take(), isbn);
    } else {
        match (nodo.izquierdo.take(), nodo.derecho.take()) {
            (None, None) => return None,
            (Some(izq), None) => return Some(izq),
            (None, Some(der)) => return Some(der),
            (Some(izq), Some(der)) => {
                let sucesor = obtener_minimo(&der).clone();
                nodo.izquierdo = Some(izq);
                nodo.derecho = eliminar(Some(der), sucesor.isbn);
                nodo.libro = sucesor;
            }
        }
    }

    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    if balance > 1 {
        let bal_izq = obtener_balance(nodo.izquierdo.as_ref().unwrap());
        if bal_izq >= 0 {
            return Some(rotar_derecha(nodo));
        } else {
            let hijo_izq = nodo.izquierdo.take().unwrap();
            nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
            return Some(rotar_derecha(nodo));
        }
    }
    if balance < -1 {
        let bal_der = obtener_balance(nodo.derecho.as_ref().unwrap());
        if bal_der <= 0 {
            return Some(rotar_izquierda(nodo));
        } else {
            let hijo_der = nodo.derecho.take().unwrap();
            nodo.derecho = Some(rotar_derecha(hijo_der));
            return Some(rotar_izquierda(nodo));
        }
    }

    Some(nodo)
}

fn buscar(nodo: &Option<Box<Nodo>>, isbn: u32) -> Option<&Libro> {
    let n = nodo.as_ref()?;
    if isbn == n.libro.isbn {
        Some(&n.libro)
    } else if isbn < n.libro.isbn {
        buscar(&n.izquierdo, isbn)
    } else {
        buscar(&n.derecho, isbn)
    }
}

// Retorna la altura total del arbol (ya esta guardada en la raiz)
fn altura_total(nodo: &Option<Box<Nodo>>) -> i32 {
    obtener_altura(nodo)
}

// Cuenta cuantos nodos tiene el arbol recorriendo todos
fn contar_nodos(nodo: &Option<Box<Nodo>>) -> u32 {
    match nodo {
        None => 0,
        Some(n) => 1 + contar_nodos(&n.izquierdo) + contar_nodos(&n.derecho),
    }
}

// El ISBN mas alto siempre esta en el nodo mas a la derecha
fn isbn_mas_alto(nodo: &Option<Box<Nodo>>) -> Option<&Libro> {
    let n = nodo.as_ref()?;
    match &n.derecho {
        None => Some(&n.libro),
        Some(_) => isbn_mas_alto(&n.derecho),
    }
}








fn imprimir(nodo: &Option<Box<Nodo>>, nivel: usize) {
    if let Some(n) = nodo {
        imprimir(&n.derecho, nivel + 1);
        println!("{:indent$}[ISBN: {}] {}", "", n.libro.isbn, n.libro.titulo, indent = nivel * 4);
        imprimir(&n.izquierdo, nivel + 1);
    }
}







fn main() {
    let mut raiz: Option<Box<Nodo>> = None;
    let datos = vec![
        (10, "El Quijote"), (20, "1984"), (30, "Hamlet"),
        (5, "Fahrenheit 451"), (2, "La Odisea"), (25, "El Principito"),
    ];

    println!("--- Sistema de Inventario de Librería (AVL) ---");
    for (isbn, titulo) in datos {
        let libro = Libro { isbn, titulo: titulo.to_string() };
        raiz = Some(insertar(raiz.take(), libro));
    }

    imprimir(&raiz, 0);
    // --- ESPACIO PARA TUS PRUEBAS ---




    println!("\n--- Motor de Consulta ---");

    match buscar(&raiz, 5) {
        Some(libro) => println!("Encontrado: ISBN {} - {}", libro.isbn, libro.titulo),
        None => println!("ISBN no encontrado."),
    }

    match buscar(&raiz, 1) {
        Some(libro) => println!("Encontrado: ISBN {} - {}", libro.isbn, libro.titulo),
        None => println!("ISBN no encontrado."),
    }




    println!("\n--- Mantenimiento (Eliminacion) ---");

    // Caso 1: nodo hoja 
    println!("\nEliminando ISBN 2 (nodo hoja)");
    raiz = eliminar(raiz.take(), 2);
    imprimir(&raiz, 0);

    // Caso 2: nodo con un hijo 
    println!("\nEliminando ISBN 30 (nodo con un hijo");
    raiz = eliminar(raiz.take(), 30);
    imprimir(&raiz, 0);

    // Caso 3: nodo con dos hijos
    println!("\nEliminando ISBN 20 (nodo con 2 hijos)");
    raiz = eliminar(raiz.take(), 20);
    imprimir(&raiz, 0);




    println!("\n--- Estadisticas del arbol ---");
    println!("Altura total   : {}", altura_total(&raiz));
    println!("Total de nodos : {}", contar_nodos(&raiz));
    match isbn_mas_alto(&raiz) {
        Some(libro) => println!("ISBN mas alto  : {} - {}", libro.isbn, libro.titulo),
        None => println!("El arbol esta vacio."),
    }
}

