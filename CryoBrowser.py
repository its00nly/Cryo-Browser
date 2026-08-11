import os
# Silences terminal log spam
os.environ["QTWEBENGINE_CHROMIUM_FLAGS"] = "--disable-logging"

from PySide6.QtGui import QColor, QIcon, QFont, QShortcut, QKeySequence 
from PySide6.QtWidgets import QApplication, QLineEdit, QVBoxLayout, QWidget, QTabWidget, QPushButton, QHBoxLayout, QFileDialog, QMessageBox, QSplashScreen, QLabel, QSplitter 
from PySide6.QtWebEngineWidgets import QWebEngineView
from PySide6.QtCore import QUrl, Qt, QTimer 

app = QApplication([])

# ==========================================
# 1. SHOW THE SPLASH SCREEN IMMEDIATELY
# ==========================================
splash_widget = QWidget()
splash_widget.setWindowFlags(Qt.SplashScreen | Qt.FramelessWindowHint)
splash_widget.setStyleSheet("background-color: #1e1e1e; border: 2px solid #3e3e3e; border-radius: 8px;")
splash_widget.setStyleSheet("background-color: #1e1e1e; border: 2px solid #3e3e3e; border-radius: 8px;")
splash_layout = QVBoxLayout(splash_widget)

loading_text = QLabel("CRYO BROWSER\nLoading Engine...")
loading_text.setAlignment(Qt.AlignCenter)
loading_text.setStyleSheet("color: #ffffff; font-size: 24px; font-weight: bold; font-family: Arial;")
splash_layout.addWidget(loading_text)

splash_widget.resize(400, 200)

screen_geometry = app.primaryScreen().geometry()
x = (screen_geometry.width() - splash_widget.width()) // 2
y = (screen_geometry.height() - splash_widget.height()) // 2
splash_widget.move(x, y)
splash_widget.show()

app.processEvents()

# ==========================================
# MODERN DARK THEME STYLESHEET
# ==========================================
app.setStyleSheet("""
    QWidget {
        background-color: #1e1e1e;
        color: #ffffff;
        font-family: Arial, sans-serif;
    }
    QLineEdit {
        background-color: #2b2b2b;
        border: 1px solid #3c3c3c;
        padding: 4px;
        border-radius: 4px;
        color: #ffffff;
    }
    QPushButton {
        background-color: #333333;
        border: 1px solid #444444;
        border-radius: 4px;
        padding: 4px;
        color: #ffffff;
    }
    QPushButton:hover {
        background-color: #444444;
    }
    QTabWidget::pane {
        border: none;
        background-color: #1e1e1e;
    }
    QTabBar::tab {
        background-color: #2b2b2b;
        color: #aaaaaa;
        padding: 6px 12px;
        border-top-left-radius: 4px;
        border-top-right-radius: 4px;
        margin-right: 2px;
        max-width: 150px; 
    }
    QTabBar::tab:selected {
        background-color: #1e1e1e;
        color: #ffffff;
        border-bottom: 2px solid #555555;
    }
""")

window = QWidget()
window.setWindowTitle("Cryo Browser") # FIXED: Spelled correctly now!
window.setWindowIcon(QIcon("logo.ico"))
layout = QVBoxLayout(window)

# ==========================================
# WIDGET SETUP
# ==========================================
top_bar_layout = QHBoxLayout()

back_btn = QPushButton("<")
back_btn.setFixedWidth(30)

forward_btn = QPushButton(">")
forward_btn.setFixedWidth(30)

refresh_btn = QPushButton("⟳")
refresh_btn.setFixedWidth(30)

address_bar = QLineEdit()
address_bar.setPlaceholderText("Enter a URL...")

split_btn = QPushButton("◧")
split_btn.setFixedWidth(30)
split_btn.setToolTip("Toggle Split Screen")

new_tab_btn = QPushButton("+")
new_tab_btn.setFixedWidth(30)

close_tab_btn = QPushButton("X")
close_tab_btn.setFixedWidth(30)

top_bar_layout.addWidget(back_btn)
top_bar_layout.addWidget(forward_btn)
top_bar_layout.addWidget(refresh_btn)
top_bar_layout.addWidget(address_bar)
top_bar_layout.addWidget(split_btn) 
top_bar_layout.addWidget(new_tab_btn)
top_bar_layout.addWidget(close_tab_btn) 

tabs = QTabWidget()
tabs.setTabsClosable(False) 
tabs.setMovable(True)

layout.addLayout(top_bar_layout)
layout.addWidget(tabs)


# ==========================================
# FUNCTIONS
# ==========================================
def new_tab(url_str=None):
    splitter = QSplitter(Qt.Horizontal)
    
    browser1 = QWebEngineView()
    dark_color = QColor("#1e1e1e")
    browser1.setStyleSheet("background-color: #1e1e1e;")
    browser1.page().setBackgroundColor(dark_color)
    browser1.page().profile().downloadRequested.connect(handle_download)
    
    if url_str is None:
        clean_homepage_html = """
        <!DOCTYPE html>
        <html>
        <head>
            <style>
                body {
                    background-color: #1e1e1e;
                    color: white;
                    font-family: Arial, sans-serif;
                    display: flex;
                    flex-direction: column;
                    justify-content: center;
                    align-items: center;
                    height: 100vh;
                    margin: 0;
                    overflow: hidden;
                }
                .logo {
                    font-size: 38px;
                    font-weight: bold;
                    margin-bottom: 25px;
                    letter-spacing: 2px;
                    color: #ffffff;
                }
                form {
                    width: 100%;
                    max-width: 550px;
                }
                input[type="text"] {
                    width: 100%;
                    padding: 14px 20px;
                    background-color: #2b2b2b;
                    border: 1px solid #3c3c3c;
                    border-radius: 24px;
                    color: white;
                    font-size: 16px;
                    outline: none;
                    box-sizing: border-box;
                    transition: border 0.2s;
                }
                input[type="text"]:focus {
                    border: 1px solid #555555;
                }
            </style>
        </head>
        <body>
            <div class="logo">CRYO BROWSER</div>
            <form action="https://duckduckgo.com" method="get">
                <input type="text" name="q" placeholder="Search the web..." autofocus autocomplete="off">
            </form>
        </body>
        </html>
        """
        browser1.setHtml(clean_homepage_html)
    else:
        browser1.setUrl(QUrl(url_str))
    
    splitter.addWidget(browser1)
    splitter.browser1 = browser1
    splitter.browser2 = None 
    
    index = tabs.addTab(splitter, "New Tab")
    tabs.setCurrentIndex(index)

    browser1.urlChanged.connect(update_address_bar)
    browser1.titleChanged.connect(
        lambda title: tabs.setTabText(tabs.indexOf(splitter), title if title else "New Tab")
    )

    return splitter


def toggle_split_view():
    current_splitter = tabs.currentWidget()
    if not current_splitter:
        return
        
    if current_splitter.browser2 is not None:
        current_splitter.browser2.deleteLater()
        current_splitter.browser2 = None
    else:
        browser2 = QWebEngineView()
        browser2.setStyleSheet("background-color: #1e1e1e;")
        browser2.page().setBackgroundColor(QColor("#1e1e1e"))
        browser2.page().profile().downloadRequested.connect(handle_download)
        
        current_url = current_splitter.browser1.url()
        browser2.setUrl(current_url)
        
        current_splitter.addWidget(browser2)
        current_splitter.browser2 = browser2
        current_splitter.setSizes([500, 500])


def handle_download(download_item):
    suggested_path = download_item.downloadDirectory() + "/" + download_item.downloadFileName()
    file_path, _ = QFileDialog.getSaveFileName(window, "Save File As", suggested_path)
    
    if file_path:
        folder = os.path.dirname(file_path)
        filename = os.path.basename(file_path)
        
        download_item.setDownloadDirectory(folder)
        download_item.setDownloadFileName(filename)
        
        download_item.stateChanged.connect(
            lambda state: show_download_complete(state, filename)
        )
        download_item.accept()


def show_download_complete(state, filename):
    if state == 2: 
        msg = QMessageBox(window)
        msg.setWindowTitle("Download Complete")
        msg.setText(f"Successfully downloaded:\n{filename}")
        msg.setIcon(QMessageBox.Information)
        msg.show()


def update_address_bar(url):
    if tabs.currentWidget() and tabs.currentWidget().browser1 == app.sender():
        address_bar.setText(url.toString())


def current_tab_changed(index):
    splitter = tabs.widget(index)
    if splitter and splitter.browser1:
        address_bar.setText(splitter.browser1.url().toString())


def load_url():
    url = address_bar.text()
    if not url.startswith(("http://", "https://")):
        url = "https://" + url

    splitter = tabs.currentWidget()
    if splitter and splitter.browser1:
        splitter.browser1.setUrl(QUrl(url))


def close_tab(index):
    widget = tabs.widget(index)
    if widget:
        widget.deleteLater()
    tabs.removeTab(index)

    if tabs.count() == 0:
        window.close()


def close_current_tab():
    current_index = tabs.currentIndex()
    if current_index != -1:  
        close_tab(current_index)


def navigate_back():
    splitter = tabs.currentWidget()
    if splitter and splitter.browser1:
        splitter.browser1.back()


def navigate_forward():
    splitter = tabs.currentWidget()
    if splitter and splitter.browser1:
        splitter.browser1.forward()


def navigate_refresh():
    splitter = tabs.currentWidget()
    if splitter and splitter.browser1:
        splitter.browser1.reload()


# ==========================================
# CONNECT EVENTS
# ==========================================
address_bar.returnPressed.connect(load_url)
new_tab_btn.clicked.connect(lambda: new_tab())
tabs.currentChanged.connect(current_tab_changed)

back_btn.clicked.connect(navigate_back)
forward_btn.clicked.connect(navigate_forward)
refresh_btn.clicked.connect(navigate_refresh)
close_tab_btn.clicked.connect(close_current_tab)
split_btn.clicked.connect(toggle_split_view)

# ==========================================
# KEYBOARD SHORTCUTS SETUP
# ==========================================
shortcut_new_tab = QShortcut(QKeySequence("Ctrl+T"), window)
shortcut_new_tab.activated.connect(lambda: new_tab())

shortcut_close_tab = QShortcut(QKeySequence("Ctrl+W"), window)
shortcut_close_tab.activated.connect(close_current_tab)

shortcut_refresh = QShortcut(QKeySequence("Ctrl+R"), window)
shortcut_refresh.activated.connect(navigate_refresh)

# Open initial tab
new_tab()

window.resize(1000, 700)

# ==========================================
# HIDE SPLASH AND SHOW MAIN APPLICATION
# ==========================================
splash_widget.close()
window.show()

app.exec()

