//! NoOBS para Linux: o ponto de entrada.

fn main() -> Result<(), aylis::Error> {
    noobs::app()?.run()
}
