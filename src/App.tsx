import { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import chromeIcon from './assets/chrome.png';
import edgeIcon from './assets/edge.png';
import textIcon from './assets/text.png';

type ClipAction = 'text' | 'edge' | 'chrome';

type Clip = {
  id: string;
  content: string;
  action: ClipAction;
  copyCount: number;
  createdAt: string;
  updatedAt: string;
};

type ClipResponse = {
  clips: Clip[];
  warning: string | null;
};

const ACTION_OPTIONS: Array<{
  value: ClipAction;
  label: string;
  icon: string;
}> = [
  { value: 'text', label: '复制文本', icon: textIcon },
  { value: 'edge', label: 'Edge 打开', icon: edgeIcon },
  { value: 'chrome', label: 'Chrome 打开', icon: chromeIcon },
];

function App() {
  const [clips, setClips] = useState<Clip[]>([]);
  const [warning, setWarning] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [draft, setDraft] = useState('');
  const [action, setAction] = useState<ClipAction>('text');
  const [isAdding, setIsAdding] = useState(false);
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [selectedClipId, setSelectedClipId] = useState<string | null>(null);
  const textareaRef = useRef<HTMLTextAreaElement | null>(null);
  const clipItemRefs = useRef(new Map<string, HTMLButtonElement>());

  useEffect(() => {
    void refreshClips();

    const handleFocus = () => {
      setSelectedClipId(null);
      void refreshClips();
    };

    window.addEventListener('focus', handleFocus);

    return () => {
      window.removeEventListener('focus', handleFocus);
    };
  }, []);

  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        if (isAdding) {
          setIsAdding(false);
          setDraft('');
          setAction('text');
          setError(null);
          return;
        }

        void invoke('hide_panel');
        return;
      }

      if (isAdding || (event.key !== 'ArrowUp' && event.key !== 'ArrowDown') || clips.length === 0) {
        return;
      }

      event.preventDefault();
      const currentIndex = clips.findIndex((clip) => clip.id === selectedClipId);
      const nextIndex =
        event.key === 'ArrowDown'
          ? currentIndex < 0
            ? 0
            : Math.min(currentIndex + 1, clips.length - 1)
          : currentIndex < 0
            ? clips.length - 1
            : Math.max(currentIndex - 1, 0);

      setSelectedClipId(clips[nextIndex].id);
    };

    window.addEventListener('keydown', handleKeyDown);

    return () => {
      window.removeEventListener('keydown', handleKeyDown);
    };
  }, [clips, isAdding, selectedClipId]);

  useEffect(() => {
    if (!selectedClipId) {
      return;
    }

    const selectedItem = clipItemRefs.current.get(selectedClipId);
    selectedItem?.focus({ preventScroll: true });
    selectedItem?.scrollIntoView({ block: 'nearest' });
  }, [selectedClipId]);

  useEffect(() => {
    setSelectedClipId((current) =>
      current && clips.some((clip) => clip.id === current) ? current : null,
    );
  }, [clips]);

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

    if (action !== 'text' && !/^https?:\/\//i.test(content)) {
      setError('使用浏览器打开时，请输入以 http:// 或 https:// 开头的链接。');
      return;
    }

    setIsSubmitting(true);

    try {
      const response = await invoke<ClipResponse>('create_clip', { content, action });
      setClips(response.clips);
      setWarning(response.warning);
      setDraft('');
      setAction('text');
      setIsAdding(false);
      setError(null);
    } catch (invokeError) {
      setError(asMessage(invokeError));
    } finally {
      setIsSubmitting(false);
    }
  };

  const handleUse = async (id: string) => {
    try {
      const response = await invoke<ClipResponse>('use_clip', { id });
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
              setAction('text');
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
            <div className="action-picker">
              <span className="action-picker-label">点击后</span>
              <div className="action-options" role="radiogroup" aria-label="片段点击后的操作">
                {ACTION_OPTIONS.map((option) => (
                  <button
                    aria-checked={action === option.value}
                    aria-label={option.label}
                    className={`action-option${action === option.value ? ' selected' : ''}`}
                    disabled={isSubmitting}
                    key={option.value}
                    onClick={() => {
                      setAction(option.value);
                      setError(null);
                    }}
                    role="radio"
                    title={option.label}
                    type="button"
                  >
                    <img alt="" src={option.icon} />
                    <span>{option.label}</span>
                  </button>
                ))}
              </div>
            </div>
            <div className="composer-footer">
              <span>Enter 保存，Shift + Enter 换行，Esc 取消</span>
              <button
                className="ghost-button"
                disabled={isSubmitting}
                onClick={() => {
                  setIsAdding(false);
                  setDraft('');
                  setAction('text');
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
            clips.map((clip) => {
              const clipAction =
                ACTION_OPTIONS.find((option) => option.value === clip.action) ?? ACTION_OPTIONS[0];

              return (
                <button
                  aria-current={selectedClipId === clip.id ? 'true' : undefined}
                  className={`clip-item${selectedClipId === clip.id ? ' selected' : ''}`}
                  key={clip.id}
                  onClick={() => void handleUse(clip.id)}
                  onFocus={() => setSelectedClipId(clip.id)}
                  ref={(element) => {
                    if (element) {
                      clipItemRefs.current.set(clip.id, element);
                    } else {
                      clipItemRefs.current.delete(clip.id);
                    }
                  }}
                  type="button"
                >
                  <div className="clip-item-top">
                    <span className="clip-count">
                      <img alt="" src={clipAction.icon} />
                      {clip.action === 'text'
                        ? `复制 ${clip.copyCount} 次`
                        : `${clipAction.label.replace(' 打开', '')} · 打开 ${clip.copyCount} 次`}
                    </span>
                    <time>{formatDate(clip.updatedAt)}</time>
                  </div>
                  <pre>{clip.content}</pre>
                </button>
              );
            })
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
