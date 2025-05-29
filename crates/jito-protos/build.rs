use tonic_build::configure;


fn main() {
    std::env::set_var("PROTOC", protobuf_src::protoc());
    
    configure()
        .protoc_arg("--experimental_allow_proto3_optional")
        .compile_protos(
            &[
                "protos/auth.proto",
                "protos/block.proto",
                "protos/block_engine.proto",
                "protos/bundle.proto",
                "protos/packet.proto",
                "protos/relayer.proto",
                "protos/searcher.proto",
                "protos/trace_shred.proto",
                "protos/shared.proto",
                "protos/shredstream.proto",
            ],
            &["protos"],
        )
        .unwrap();
}
