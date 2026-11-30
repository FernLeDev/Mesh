use anyhow::{Context, Result};
use futures::StreamExt;
use libp2p::{
    identify, kad, mdns, noise,
    swarm::{NetworkBehaviour, SwarmEvent},
    tcp, yamux, Multiaddr, SwarmBuilder,
};

#[derive(NetworkBehaviour)]
struct MeshBehaviour {
    identify: identify::Behaviour,
    kad: kad::Behaviour<kad::store::MemoryStore>,
    mdns: mdns::tokio::Behaviour,
}

pub async fn run(identity: libp2p_identity::Keypair) -> Result<()> {
    let mut swarm = SwarmBuilder::with_existing_identity(identity)
        .with_tokio()
        .with_tcp(tcp::Config::default(), noise::Config::new, || yamux::Config::default())
        .context("configuring authenticated TCP transport")?
        .with_quic()
        .with_behaviour(|key| {
            let local_peer_id = key.public().to_peer_id();
            let identify = identify::Behaviour::new(identify::Config::new(
                "/mesh/0.1.0".to_owned(),
                key.public(),
            ));
            let kad = kad::Behaviour::new(
                local_peer_id,
                kad::store::MemoryStore::new(local_peer_id),
            );
            let mdns = mdns::tokio::Behaviour::new(mdns::Config::default(), local_peer_id)?;
            Ok(MeshBehaviour { identify, kad, mdns })
        })
        .context("constructing MESH network behaviours")?
        .build();

    let tcp_address: Multiaddr = "/ip4/0.0.0.0/tcp/0".parse()?;
    let quic_address: Multiaddr = "/ip4/0.0.0.0/udp/0/quic-v1".parse()?;
    swarm.listen_on(tcp_address).context("listening on TCP")?;
    swarm.listen_on(quic_address).context("listening on QUIC")?;

    println!("MESH network starting as {}", swarm.local_peer_id());
    println!("LAN discovery enabled; press Ctrl-C to stop.");
    let shutdown = tokio::signal::ctrl_c();
    tokio::pin!(shutdown);

    loop {
        tokio::select! {
            signal = &mut shutdown => {
                signal.context("waiting for shutdown signal")?;
                println!("Stopping MESH network.");
                break;
            }
            event = swarm.select_next_some() => match event {
                SwarmEvent::NewListenAddr { address, .. } => {
                    println!("Listening on {address}");
                }
                SwarmEvent::Behaviour(MeshBehaviourEvent::Mdns(mdns::Event::Discovered(peers))) => {
                    for (peer_id, address) in peers {
                        if &peer_id == swarm.local_peer_id() {
                            continue;
                        }
                        swarm.behaviour_mut().kad.add_address(&peer_id, address.clone());
                        if let Err(error) = swarm.dial(address.clone()) {
                            eprintln!("Could not dial discovered peer {peer_id} at {address}: {error}");
                        }
                        println!("Discovered LAN peer {peer_id} at {address}");
                    }
                }
                SwarmEvent::Behaviour(MeshBehaviourEvent::Mdns(mdns::Event::Expired(peers))) => {
                    for (peer_id, address) in peers {
                        swarm.behaviour_mut().kad.remove_address(&peer_id, &address);
                        println!("LAN peer {peer_id} expired at {address}");
                    }
                }
                SwarmEvent::ConnectionEstablished { peer_id, endpoint, .. } => {
                    println!("Authenticated connection established with {peer_id} via {endpoint:?}");
                }
                SwarmEvent::ConnectionClosed { peer_id, cause, .. } => {
                    println!("Connection closed with {peer_id}: {cause:?}");
                }
                SwarmEvent::Behaviour(event) => {
                    println!("Network event: {event:?}");
                }
                _ => {}
            }
        }
    }

    Ok(())
}
