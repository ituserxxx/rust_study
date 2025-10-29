use redis::aio::ConnectionManager;
use redis::AsyncCommands;

#[tokio::main]
async fn main() -> redis::RedisResult<()> {
    // 连接带账号密码的 Redis（如账号 user，密码 pass）
    let client = redis::Client::open("redis://user:pass@127.0.0.1/")?;
    let mut manager = ConnectionManager::new(client).await?;

    // set 命令
    manager.set("my_key", 42).await?;
    println!("set my_key = 42");

    // get 命令
    let val: i32 = manager.get("my_key").await?;
    println!("get my_key = {}", val);

    // incr 命令
    let new_val: i32 = manager.incr("my_key", 1).await?;
    println!("incr my_key = {}", new_val);

    // lpush/rpush/lrange 列表操作
    manager.del("my_list").await?;
    manager.lpush("my_list", "a").await?;
    manager.rpush("my_list", "b").await?;
    let list: Vec<String> = manager.lrange("my_list", 0, -1).await?;
    println!("my_list = {:?}", list);

    // 监听 list 队列（阻塞式）
    println!("开始监听 my_list 队列...");
    loop {
        let res: Option<String> = manager.blpop("my_list", 0).await?;
        if let Some(val) = res {
            println!("监听到 my_list 队列消息: {}", val);
        }
    }
    // Ok(()) // loop 不会退出
}
