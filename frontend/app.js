(() => {
  'use strict';
  const invoke = window.__TAURI__?.core?.invoke;
  const $ = (id) => document.getElementById(id);
  const state = { page: 'home', settings: null, notes: [], selectedNote: null, latestExplanation: '' };
  let toastTimer;

  function toast(message, isError = false) {
    const el = $('toast');
    el.textContent = message;
    el.classList.toggle('error', isError);
    el.classList.add('show');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => el.classList.remove('show'), 3200);
  }
  function requireInvoke() {
    if (typeof invoke !== 'function') throw new Error('MegaSparx native runtime is unavailable. Launch the installed desktop app.');
    return invoke;
  }
  function goTo(page) {
    state.page = page;
    document.querySelectorAll('.page').forEach((item) => item.classList.toggle('active', item.id === `page-${page}`));
    document.querySelectorAll('.nav-item[data-page]').forEach((item) => item.classList.toggle('active', item.dataset.page === page));
    const names = {home:['YOUR WORKSPACE','Overview'],study:['GUIDED LEARNING','Study coach'],notes:['REFERENCE LIBRARY','My notes'],tools:['LOCAL UTILITIES','Study tools'],settings:['PREFERENCES','Settings']};
    $('page-eyebrow').textContent = names[page][0];
    $('page-title').textContent = names[page][1];
  }
  function applyTheme(theme) {
    document.body.dataset.theme = theme === 'light' ? 'light' : 'dark';
    if (state.settings) state.settings.theme = document.body.dataset.theme;
  }
  async function loadSettings() {
    state.settings = await requireInvoke()('get_settings');
    $('theme-setting').value = state.settings.theme;
    $('ai-endpoint').value = state.settings.ai_endpoint;
    $('ai-model').value = state.settings.ai_model;
    $('key-status').textContent = state.settings.api_key_configured ? 'An API key is stored securely on this device.' : 'No API key configured.';
    applyTheme(state.settings.theme);
  }
  async function loadNotes() {
    state.notes = await requireInvoke()('list_notes');
    $('stat-notes').textContent = String(state.notes.length);
    $('notes-count').textContent = `${state.notes.length} ITEMS`;
    const list = $('notes-list');
    list.replaceChildren();
    if (!state.notes.length) {
      const empty = document.createElement('div'); empty.className = 'empty-state'; empty.textContent = 'No notes saved yet.'; list.append(empty); return;
    }
    for (const note of state.notes) {
      const button = document.createElement('button');
      button.className = `note-list-item${state.selectedNote === note.id ? ' selected' : ''}`;
      const title = document.createElement('strong'); title.textContent = note.title;
      const meta = document.createElement('small'); meta.textContent = new Date(note.updated_at).toLocaleString();
      button.append(title, meta);
      button.addEventListener('click', () => selectNote(note));
      list.append(button);
    }
  }
  function selectNote(note) {
    state.selectedNote = note.id;
    $('note-title').value = note.title;
    $('note-content').value = note.content;
    $('delete-note').disabled = false;
    loadNotes().catch((error) => toast(error.message, true));
  }
  function newNote() {
    state.selectedNote = null;
    $('note-title').value = '';
    $('note-content').value = '';
    $('delete-note').disabled = true;
    $('note-title').focus();
    loadNotes().catch((error) => toast(error.message, true));
  }
  async function saveNote() {
    const note = await requireInvoke()('save_note', {
      id: state.selectedNote,
      title: $('note-title').value,
      content: $('note-content').value
    });
    state.selectedNote = note.id;
    await loadNotes();
    toast('Note saved locally.');
  }
  async function deleteNote() {
    if (!state.selectedNote) return;
    await requireInvoke()('delete_note', {id: state.selectedNote});
    newNote();
    await loadNotes();
    toast('Note deleted.');
  }
  async function runStudyCoach() {
    const text = $('study-prompt').value.trim();
    const studentWork = $('student-work').value;
    if (!text) { toast('Enter the topic or question first.', true); return; }
    const button = $('explain-button');
    button.disabled = true;
    button.textContent = 'Building explanation…';
    $('response-status').textContent = 'WORKING';
    $('response-body').classList.remove('placeholder');
    $('response-body').textContent = 'The tutor is preparing a guided explanation…';
    $('response-actions').hidden = true;
    try {
      const result = await requireInvoke()('explain_with_ai', {text, studentWork});
      state.latestExplanation = result;
      $('response-body').textContent = result;
      $('response-status').textContent = 'READY';
      $('response-actions').hidden = false;
    } catch (error) {
      $('response-body').textContent = error.message || String(error);
      $('response-status').textContent = 'ERROR';
      toast(error.message || String(error), true);
    } finally {
      button.disabled = false;
      button.innerHTML = 'Explain the method <span>→</span>';
    }
  }
  async function saveExplanationAsNote() {
    if (!state.latestExplanation) return;
    const title = ($('study-prompt').value.trim().split('\n')[0] || 'Study explanation').slice(0, 180);
    await requireInvoke()('save_note', {id:null, title, content:state.latestExplanation});
    await loadNotes();
    toast('Explanation saved to notes.');
  }
  async function openResource() {
    await requireInvoke()('open_resource', {url:$('resource-url').value});
    toast('Opened in your default browser.');
  }
  async function processImage() {
    const path = $('image-path').value.trim();
    if (!path) { toast('Enter the full path to an image file.', true); return; }
    $('image-result').textContent = 'Processing image…';
    try {
      const output = await requireInvoke()('process_image', {path, maxDimension:Number($('image-size').value)});
      $('image-result').textContent = `Saved optimized copy: ${output}`;
      toast('Image copy created.');
    } catch (error) {
      $('image-result').textContent = error.message || String(error);
      toast(error.message || String(error), true);
    }
  }
  async function saveSettings() {
    const next = {
      theme:$('theme-setting').value,
      ai_endpoint:$('ai-endpoint').value.trim(),
      ai_model:$('ai-model').value.trim(),
      api_key_configured:Boolean(state.settings?.api_key_configured)
    };
    const key = $('api-key').value.trim();
    if (key) await requireInvoke()('set_api_key', {value:key});
    state.settings = await requireInvoke()('save_settings', {settings:next});
    $('api-key').value = '';
    $('key-status').textContent = state.settings.api_key_configured ? 'An API key is stored securely on this device.' : 'No API key configured.';
    applyTheme(state.settings.theme);
    toast('Settings saved.');
  }

  document.querySelectorAll('.nav-item[data-page]').forEach((button) => button.addEventListener('click', () => goTo(button.dataset.page)));
  document.querySelectorAll('[data-goto]').forEach((button) => button.addEventListener('click', () => goTo(button.dataset.goto)));
  $('theme-toggle').addEventListener('click', () => {
    const theme = document.body.dataset.theme === 'dark' ? 'light' : 'dark';
    $('theme-setting').value = theme;
    applyTheme(theme);
  });
  $('theme-setting').addEventListener('change', (event) => applyTheme(event.target.value));
  $('study-prompt').addEventListener('input', () => $('prompt-count').textContent = `${$('study-prompt').value.length.toLocaleString()} / 8,000`);
  $('explain-button').addEventListener('click', () => runStudyCoach().catch((error) => toast(error.message, true)));
  $('clear-study').addEventListener('click', () => {
    $('study-prompt').value = ''; $('student-work').value = ''; $('prompt-count').textContent = '0 / 8,000';
    $('response-body').className = 'response-body placeholder';
    $('response-body').innerHTML = '<div class="response-mark">✳</div><strong>Your explanation will appear here.</strong><p>The coach focuses on the underlying idea, the reasoning and one practical next step rather than giving you a ready-to-submit answer.</p>';
    $('response-actions').hidden = true; $('response-status').textContent = 'READY'; state.latestExplanation = '';
  });
  $('save-explanation').addEventListener('click', () => saveExplanationAsNote().catch((error) => toast(error.message, true)));
  $('copy-explanation').addEventListener('click', async () => {
    try { await navigator.clipboard.writeText(state.latestExplanation); toast('Explanation copied.'); }
    catch { toast('Clipboard access was not available.', true); }
  });
  $('new-note').addEventListener('click', newNote);
  $('save-note').addEventListener('click', () => saveNote().catch((error) => toast(error.message, true)));
  $('delete-note').addEventListener('click', () => deleteNote().catch((error) => toast(error.message, true)));
  $('open-resource').addEventListener('click', () => openResource().catch((error) => toast(error.message, true)));
  $('process-image').addEventListener('click', () => processImage().catch((error) => toast(error.message, true)));
  $('save-settings').addEventListener('click', () => saveSettings().catch((error) => toast(error.message, true)));

  (async () => {
    try { await loadSettings(); await loadNotes(); }
    catch (error) { toast(error.message || String(error), true); }
  })();
})();
