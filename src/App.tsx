import { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';

type Clip = {
  id: string;
  content: string;
  copyCount: number;
  createdAt: string;
  updatedAt: string;
};

type ClipResponse = {
  clips: Clip[];
  warning: string | null;
};

function App() {
  const [clips, setClips] = useState<Clip[]>([]);
  const [warning, setWarning] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [draft, setDraft] = useState('');
  const [isAdding, setIsAdding] = useState(false);
  const [isSubmitting, setIsSubmitting] = useState(false);
  const textareaRef = useRef<HTMLTextAreaElement | null>(null);

  useEffect(() => {
    void refreshClips();

    const handleFocus = () => {
      void refreshClips();
    };

    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        if (isAdding) {
          setIsAdding(false);
          setDraft('');
          setError(null);
          return;
        }

        void invoke('hide_panel');
      }
    };

    window.addEventListener('focus', handleFocus);
    window.addEventListener('keydown', handleKeyDown);

    return () => {
      window.removeEventListener('focus', handleFocus);
      window.removeEventListener('keydown', handleKeyDown);
    };
  }, [isAdding]);

  useEffect(() => {
    if (!isAdding || !textareaRef.current) {
      return;
    }

    textareaRef.current.focus();
    textareaRef.current.select();
  }, [isAdding]);

  const refreshClips = async () => {
    try {
      const response = await invoke<ClipResponse>('list_clips');
      setClips(response.clips);
      setWarning(response.warning);
      setError(null);
    } catch (invokeError) {
      setError(asMessage(invokeError));
    }
  };

  const handleSave = async () => {
    const content = draft.trim();

    if (!content) {
      setError('请输入要保存的文本内容。');
      return;
    }

    setIsSubmitting(true);

    try {
      const response = await invoke<ClipResponse>('create_clip', { content });
      setClips(response.clips);
      setWarning(response.warning);
      setDraft('');
      setIsAdding(false);
      setError(null);
    } catch (invokeError) {
      setError(asMessage(invokeError));
    } finally {
      setIsSubmitting(false);
    }
  };

  const handleCopy = async (id: string) => {
    try {
      const response = await invoke<ClipResponse>('copy_clip', { id });
      setClips(response.clips);
      setWarning(response.warning);
      setError(null);
    } catch (invokeError) {
      setError(asMessage(invokeError));
    }
  };

  return (
    <main className="panel-shell">
      <section className="panel-card">
        <header className="panel-header">
          <div>
            <p className="eyebrow">Dev Clipboard</p>
            <h1>开发剪贴板</h1>
          </div>
          <button
            className="primary-button"
            disabled={isSubmitting}
            onClick={() => {
              setIsAdding(true);
              setError(null);
            }}
            type="button"
          >
            新增
          </button>
        </header>

        {warning ? <p className="banner warning">{warning}</p> : null}
        {error ? <p className="banner error">{error}</p> : null}

        {isAdding ? (
          <section className="composer">
            <textarea
              className="composer-input"
              onChange={(event) => setDraft(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === 'Enter' && !event.shiftKey) {
                  event.preventDefault();
                  void handleSave();
                }
              }}
              placeholder="输入要保存的代码片段。按 Enter 保存，Shift + Enter 换行。"
              ref={textareaRef}
              rows={5}
              value={draft}
            />
            <div className="composer-footer">
              <span>Enter 保存，Shift + Enter 换行，Esc 取消</span>
              <button
                className="ghost-button"
                disabled={isSubmitting}
                onClick={() => {
                  setIsAdding(false);
                  setDraft('');
                  setError(null);
                }}
                type="button"
              >
                取消
              </button>
            </div>
          </section>
        ) : null}

        <section className="clip-list" role="list">
          {clips.length === 0 ? (
            <div className="empty-state">
              <p>还没有保存任何片段。</p>
              <span>点击右上角“新增”开始保存常用文本或代码。</span>
            </div>
          ) : (
            clips.map((clip) => (
              <button
                className="clip-item"
                key={clip.id}
                onClick={() => void handleCopy(clip.id)}
                type="button"
              >
                <div className="clip-item-top">
                  <span className="clip-count">复制 {clip.copyCount} 次</span>
                  <time>{formatDate(clip.updatedAt)}</time>
                </div>
                <pre>{clip.content}</pre>
              </button>
            ))
          )}
        </section>
      </section>
    </main>
  );
}

function asMessage(value: unknown) {
  if (typeof value === 'string') {
    return value;
  }

  if (value instanceof Error) {
    return value.message;
  }

  return '发生了未预期的错误。';
}

function formatDate(value: string) {
  const date = new Date(value);

  if (Number.isNaN(date.getTime())) {
    return '刚刚更新';
  }

  return new Intl.DateTimeFormat('zh-CN', {
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
  }).format(date);
}

export default App;
