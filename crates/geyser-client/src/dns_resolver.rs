use hickory_resolver::TokioAsyncResolver;
use hyper_util::client::legacy::connect::dns::Name;
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::future::Future;
use std::task::{Context, Poll};
use tower_service::Service;
use tokio::task::JoinHandle;

#[derive(Clone)]
pub struct HickoryDnsResolver(pub TokioAsyncResolver);



impl Service<Name> for HickoryDnsResolver {
    type Response = std::vec::IntoIter<SocketAddr>;
    type Error = io::Error;
    type Future = HickFuture;
    //Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;


    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), io::Error>> {
        Poll::Ready(Ok(()))
    }

    // fn call(&mut self, name: Name) -> Self::Future {
    //     let resolver = self.0.clone();
    //     Box::pin(async move {
    //         let response = resolver.lookup_ip(name.as_str()).await
    //             .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

            
    //         let addrs: Vec<SocketAddr> = response
    //             .iter()
    //             .map(|ip| SocketAddr::new(ip, 2035))  // Adjust port if needed
    //             .collect();
            
    //         Ok(addrs.into_iter())
    //     })
    // }



    fn call(&mut self, name: Name) -> Self::Future {
        let resolver = self.0.clone();

        log::debug!("resolve: {:?}", name.as_str());

        let blocking = tokio::task::spawn( async move {
            let response = match resolver.lookup_ip(name.as_str()).await
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e)) {
                    Ok(response) => {
                        log::debug!("Dns: {:?}: ", &response);
                        response
                    }
                    Err(e) => {
                        panic!("Lookup Error: {:?}", e);                    
                    }
                };
            
            let addrs: Vec<SocketAddr> = response
                .iter()
                .map(|ip| { 
                    SocketAddr::new(ip, 0)
                })  // Adjust port if needed
                .collect();

            Ok(addrs.into_iter())
        });


        HickFuture{ inner: blocking }
    }
    
}


pub struct HickFuture {
    inner: JoinHandle<Result<std::vec::IntoIter<SocketAddr>, io::Error>>,
}

impl Future for HickFuture {
    type Output = Result<std::vec::IntoIter<SocketAddr>, io::Error>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        Pin::new(&mut self.inner).poll(cx).map(|res| match res {
            Ok(Ok(addrs)) => Ok(addrs),
            Ok(Err(err)) => {
                log::error!("Hick background task failed: {:?}", &err);
                Err(err)
            }
            Err(join_err) => {
                if join_err.is_cancelled() {
                    Err(io::Error::new(io::ErrorKind::Interrupted, join_err))
                } else {
                    panic!("Hick background task failed: {:?}", join_err)
                }
            }
        })
    }


    // fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
    //    Pin::new(&mut self.inner).poll(cx).map(|res| match res {
    //         Ok(Ok(addrs)) => Ok(addrs),
    //         Ok(Err(err)) => {
    //             log::error!("Hick background task failed: {:?}", &err);
    //             Err(err)
    //         }
    //         Err(join_err) => {
    //             panic!("Hick background task failed: {:?}", join_err)
                
    //         }
    //     })
    // }
}


#[cfg(test)]
mod test {

    use hickory_resolver::TokioAsyncResolver;
    use hickory_resolver::config::{ResolverConfig, ResolverOpts};
    use super::HickoryDnsResolver;
    use std::fmt::Write;
    use std::net::SocketAddr;
    use std::time::Instant;
    use std::io;



    #[tokio::test]
    async fn call()  {

        let name = "cockfights-inchworm-hhoiorlful-dedicated-lb.helius-rpc.com";
        
        let resolver = hickory_resolver::TokioAsyncResolver::tokio(ResolverConfig::google(), ResolverOpts::default());
        // .map_err(|e| io::Error::new(io::ErrorKind::Other, e)).unwrap();
        let dns_resolver = HickoryDnsResolver(resolver);
        
        let now = Instant::now();
        let response = dns_resolver.0.lookup_ip(name).await
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e)).expect("lookup error");
        

        response.into_iter() 
        .for_each(|ip| {            
           print!("IP: {:?} \n", ip);
        });

        print!("time elapsed: {:?}", &now.elapsed().as_millis());
    }

}