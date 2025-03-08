use tonic_build::configure;

fn main() -> anyhow::Result<()> {
    std::env::set_var("PROTOC", protobuf_src::protoc());

    configure()
    .compile_protos(
        &[
            "proto/geyser.proto",
            "proto/solana-storage.proto"
        ],
        &["proto"],
    )
    .unwrap();

    Ok(())
}
