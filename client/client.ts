const [bibliotecaPDA] = anchor.web3.PublicKey.findProgramAddressSync(
  [Buffer.from("biblioteca"), pg.wallet.publicKey.toBuffer()],
  pg.program.programId
);

async function probarPrograma() {
  try {
    console.log("Intentando crear biblioteca en:", bibliotecaPDA.toBase58());

    const tx = await pg.program.methods
      .crearBiblioteca("Mi Biblioteca de Certificacion")
      .accounts({
        owner: pg.wallet.publicKey,
        biblioteca: bibliotecaPDA,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    console.log("¡Éxito! Transacción:", tx);

    // Verificamos que se guardó
    const cuenta = await pg.program.account.biblioteca.fetch(bibliotecaPDA);
    console.log("Nombre guardado en blockchain:", cuenta.nBiblioteca);
  } catch (err) {
    console.error("Error detallado:", err);
  }
}

probarPrograma();
