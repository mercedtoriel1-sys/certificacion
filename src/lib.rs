use anchor_lang::prelude::*;

// ID DE PROGRAMA
declare_id!("F58D4Bniz6B3A56ygw4geFW9mFUSFWQmzbY6LUtuRxZ7");

#[program]
pub mod biblioteca {
    use super::*;

    // crear Inicializa la cuenta de la biblioteca ---
    // Recibe el nombre de la biblioteca y prepara para libros.
    pub fn crear_biblioteca(ctx: Context<NuevaBiblioteca>, n_biblioteca: String) -> Result<()> {
        let biblioteca = &mut ctx.accounts.biblioteca;
        biblioteca.owner = ctx.accounts.owner.key(); // Guarda la wallet
        biblioteca.n_biblioteca = n_biblioteca;
        biblioteca.libros = Vec::new(); // Inicializa la lista de libros vacía
        Ok(())
    }

    //  Agrega un nuevo libro al sistema
    // Define el precio en Lamports y vincula el libro al creador (owner).
    pub fn agregar_libro(ctx: Context<AgregarLibro>, titulo: String, precio: u64) -> Result<()> {
        let libro = &mut ctx.accounts.libro;
        let biblioteca = &mut ctx.accounts.biblioteca;

        libro.owner = ctx.accounts.owner.key(); // Clave para validar permisos
        libro.titulo = titulo;
        libro.precio = precio;
        libro.biblioteca = biblioteca.key();
        libro.comprado = false;

        // Guarda la dirección del libro enla biblioteca
        biblioteca.libros.push(libro.key());
        Ok(())
    }

    // muestralos datos del libro
    // Permite visualizar la información en la terminal de Solana (logs).
    pub fn ver_libro(ctx: Context<VerLibro>) -> Result<()> {
        let libro = &ctx.accounts.libro;
        msg!(
            "Libro: {} | Precio: {} | Comprado: {}",
            libro.titulo,
            libro.precio,
            libro.comprado
        );
        Ok(())
    }

    // Edita título o precio del libro
    // Solo el dueño (owner) tiene permiso para ejecutar esta instrucción.
    pub fn editar_libro(
        ctx: Context<EditarLibro>,
        nuevo_titulo: String,
        nuevo_precio: u64,
    ) -> Result<()> {
        let libro = &mut ctx.accounts.libro;
        libro.titulo = nuevo_titulo;
        libro.precio = nuevo_precio;
        msg!("Libro editado con éxito");
        Ok(())
    }

    //  Elimina la cuenta y recupera la renta ---
    // Saca el libro de la lista y cierra la cuenta devolviendo los SOL al owner.
    pub fn eliminar_libro(ctx: Context<EliminarLibro>) -> Result<()> {
        let biblioteca = &mut ctx.accounts.biblioteca;
        let libro_key = ctx.accounts.libro.key();
        // Elimina la referencia del libro del vector de la biblioteca
        biblioteca.libros.retain(|&x| x != libro_key);
        Ok(())
    }

    //  pago (Transferencia de fondos) ---
    // Mueve Lamports de una cuenta a otra usando el System Program de Solana.
    pub fn pagar_libro(ctx: Context<PagarLibro>) -> Result<()> {
        let libro = &mut ctx.accounts.libro;
        require!(!libro.comprado, Errores::LibroYaComprado);

        // Validaciones de seguridad para asegurar el pago
        require!(
            libro.biblioteca == ctx.accounts.biblioteca.key(),
            Errores::LibroNoPertenece
        );

        let monto = libro.precio;
        // Prepara la instrucción de transferencia nativa de Solana
        let ix = anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.usuario.key(),
            &ctx.accounts.owner.key(),
            monto,
        );

        // Invoca al programa del sistema para mover el dinero
        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                ctx.accounts.usuario.to_account_info(),
                ctx.accounts.owner.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
        )?;

        libro.comprado = true; // Actualiza el estado a comprado
        Ok(())
    }
}

//valida cuentas

#[derive(Accounts)]
pub struct NuevaBiblioteca<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        init,
        payer = owner,
        space = 8 + 32 + 64 + 324, // Reserva espacio en bytes para los datos
        seeds = [b"biblioteca", owner.key().as_ref()], // Genera una PDA basada en la wallet
        bump
    )]
    pub biblioteca: Account<'info, Biblioteca>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AgregarLibro<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(mut, constraint = biblioteca.owner == owner.key() @ Errores::NoEresElOwner)]
    pub biblioteca: Account<'info, Biblioteca>,
    #[account(init, payer = owner, space = 8 + 64 + 8 + 32 + 1)]
    pub libro: Account<'info, Libro>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct VerLibro<'info> {
    pub libro: Account<'info, Libro>,
}

#[derive(Accounts)]
pub struct EditarLibro<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut, 
        has_one = owner @ Errores::NoEresElOwner, // Verifica el dueño del libro
        constraint = libro.biblioteca == biblioteca.key() @ Errores::LibroNoPertenece
    )]
    pub libro: Account<'info, Libro>,
    pub biblioteca: Account<'info, Biblioteca>,
}

#[derive(Accounts)]
pub struct EliminarLibro<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut,
        close = owner, // para cerrar la cuenta y devolver el SOL
        constraint = libro.biblioteca == biblioteca.key() @ Errores::LibroNoPertenece,
        constraint = biblioteca.owner == owner.key() @ Errores::NoEresElOwner
    )]
    pub libro: Account<'info, Libro>,
    #[account(mut)]
    pub biblioteca: Account<'info, Biblioteca>,
}

#[derive(Accounts)]
pub struct PagarLibro<'info> {
    #[account(mut)]
    pub usuario: Signer<'info>,
    #[account(mut)]
    ///  Esta cuenta solo recibe fondos
    pub owner: AccountInfo<'info>,
    #[account(mut)]
    pub libro: Account<'info, Libro>,
    pub biblioteca: Account<'info, Biblioteca>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct Biblioteca {
    pub owner: Pubkey,
    pub n_biblioteca: String,
    pub libros: Vec<Pubkey>, // Lista de  los libros
}

#[account]
pub struct Libro {
    pub owner: Pubkey,
    pub titulo: String,
    pub precio: u64,
    pub biblioteca: Pubkey,
    pub comprado: bool,
}

// mensajes de error
#[error_code]
pub enum Errores {
    #[msg("No eres el propietario de la biblioteca")]
    NoEresElOwner,
    #[msg("El libro no pertenece a esta biblioteca")]
    LibroNoPertenece,
    #[msg("El libro ya fue comprado")]
    LibroYaComprado,
}
