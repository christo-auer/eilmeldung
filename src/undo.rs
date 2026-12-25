use std::fmt::Display;

use news_flash::models::{ArticleID, Marked, Read, TagID};

pub mod prelude {
    pub use super::UndoOperation;
}

#[derive(Clone)]
pub enum UndoOperation {
    ChangeRead(Vec<ArticleID>, Read),
    ChangeMarked(Vec<ArticleID>, Marked),
    AddTag(Vec<ArticleID>, TagID),
    RemoveTag(Vec<ArticleID>, TagID),
}

impl Display for UndoOperation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UndoOperation::ChangeRead(articles, read) => {
                let read_str = if matches!(read, Read::Read) {
                    "read"
                } else {
                    "unread"
                };
                write!(f, "undo set {} articles as {read_str}", articles.len())
            }
            UndoOperation::ChangeMarked(articles, marked) => {
                let marked_str = if matches!(marked, Marked::Marked) {
                    "marked"
                } else {
                    "unmarked"
                };
                write!(f, "undo set {} articles as {marked_str}", articles.len())
            }
            UndoOperation::AddTag(article_ids, _) => {
                write!(f, "undo add tag to {}", article_ids.len())
            }
            UndoOperation::RemoveTag(article_ids, _) => {
                write!(f, "undo remove tag from {} articles", article_ids.len())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{
        io::{Read as _, Write as _},
        net::TcpListener,
        time::Duration,
    };

    use news_flash::{
        NewsFlash,
        models::{ArticleFilter, PluginID, Url},
    };
    use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

    use super::*;
    use crate::prelude::*;

    const FEED: &str = r#"<?xml version="1.0"?><rss version="2.0"><channel><title>Feed</title>
<item><title>One</title><guid isPermaLink="false">1</guid></item>
<item><title>Two</title><guid isPermaLink="false">2</guid></item>
</channel></rss>"#;

    fn serve_feed() -> Url {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/feed.xml", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let _ = stream.read(&mut [0; 4096]);
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Type: application/rss+xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{FEED}",
                    FEED.len()
                );
            }
        });
        Url::parse(&url).unwrap()
    }

    async fn wait_for_operation(receiver: &mut UnboundedReceiver<Message>) {
        loop {
            match receiver.recv().await.unwrap() {
                Message::Event(
                    Event::AsyncArticlesSetReadFinished | Event::AsyncArticlesMarkFinished,
                ) => return,
                Message::Event(Event::AsyncOperationFailed(error, _)) => panic!("{error}"),
                _ => {}
            }
        }
    }

    #[tokio::test]
    async fn undo_keeps_status_of_unchanged_articles() {
        let dir = std::env::temp_dir().join(format!("eilmeldung-undo-{}", std::process::id()));
        let client = build_client(Duration::from_secs(10)).unwrap();
        let news_flash = NewsFlash::builder()
            .plugin(PluginID::new("local_rss"))
            .data_dir(&dir)
            .config_dir(&dir)
            .create()
            .await
            .unwrap();
        news_flash
            .add_feed(&serve_feed(), None, None, &client)
            .await
            .unwrap();
        news_flash.sync(&client, Default::default()).await.unwrap();

        let articles = news_flash
            .get_article_ids(ArticleFilter::default())
            .await
            .unwrap();
        assert_eq!(articles.len(), 2);
        let before = vec![articles[0].clone()];

        let (sender, mut receiver) = unbounded_channel();
        let utils = NewsFlashUtils::new(&Config::default(), news_flash, client, sender);

        // first article is already read and marked
        utils.set_article_status(before.clone(), Read::Read, true);
        wait_for_operation(&mut receiver).await;
        utils.set_article_marked(before.clone(), Marked::Marked, true);
        wait_for_operation(&mut receiver).await;

        // changing both articles and undoing it must only reset the second one
        utils.set_article_status(articles.clone(), Read::Read, true);
        wait_for_operation(&mut receiver).await;
        utils.set_article_marked(articles.clone(), Marked::Marked, true);
        wait_for_operation(&mut receiver).await;
        for _ in 0..2 {
            utils.undo_last_operation().await.unwrap();
            wait_for_operation(&mut receiver).await;
        }

        let news_flash = utils.news_flash_lock.read().await;
        let read = news_flash
            .get_article_ids(ArticleFilter::read_ids(articles.clone(), Read::Read))
            .await
            .unwrap();
        let marked = news_flash
            .get_article_ids(ArticleFilter::marked_ids(articles, Marked::Marked))
            .await
            .unwrap();
        let _ = std::fs::remove_dir_all(&dir);

        assert_eq!(read, before);
        assert_eq!(marked, before);
    }
}
