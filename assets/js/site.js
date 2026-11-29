/* Small, progressive enhancements for the reading journal. */
(() => {
  "use strict";

  const ready = (callback) => {
    if (document.readyState === "loading") {
      document.addEventListener("DOMContentLoaded", callback, { once: true });
    } else {
      callback();
    }
  };

  ready(() => {
    const filterButtons = [...document.querySelectorAll("[data-filter]")];
    const articles = [...document.querySelectorAll("[data-article]")];
    const resultCount = document.querySelector("[data-result-count]");
    const emptyState = document.querySelector("[data-empty-state]");

    if (filterButtons.length && articles.length) {
      const applyFilter = (filter) => {
        let visibleCount = 0;
        articles.forEach((article) => {
          const categories = (article.dataset.category || "").split(/[\s,]+/);
          const visible = filter === "all" || categories.includes(filter);
          article.hidden = !visible;
          if (visible) visibleCount += 1;
        });
        filterButtons.forEach((button) => {
          button.setAttribute(
            "aria-pressed",
            String(button.dataset.filter === filter),
          );
        });
        if (resultCount) resultCount.textContent = `${visibleCount} 篇笔记`;
        if (emptyState) emptyState.hidden = visibleCount !== 0;
      };
      filterButtons.forEach((button) => {
        button.addEventListener("click", () =>
          applyFilter(button.dataset.filter),
        );
      });
      const initialFilter = filterButtons.find(
        (button) => button.getAttribute("aria-pressed") === "true",
      );
      applyFilter(initialFilter ? initialFilter.dataset.filter : "all");
    }

    document.querySelectorAll(".hand-demo").forEach((demo) => {
      const cards = [...demo.querySelectorAll("[data-card]")];
      if (!cards.length) return;
      let selectedIndex = Math.min(2, cards.length - 1);
      const title =
        demo.querySelector("[data-demo-title]") ||
        document.querySelector("[data-demo-title]");
      const description =
        demo.querySelector("[data-demo-description]") ||
        document.querySelector("[data-demo-description]");
      const preview = (index) => {
        demo.dataset.active = String(index);
        if (title && cards[index].dataset.cardTitle)
          title.textContent = cards[index].dataset.cardTitle;
        if (description && cards[index].dataset.cardDescription)
          description.textContent = cards[index].dataset.cardDescription;
      };
      const select = (index) => {
        selectedIndex = index;
        cards.forEach((card, cardIndex) => {
          card.setAttribute(
            "aria-pressed",
            String(cardIndex === selectedIndex),
          );
        });
        preview(selectedIndex);
      };
      const restorePreview = () => {
        const focusedIndex = cards.findIndex(
          (card) =>
            card === document.activeElement ||
            card.contains(document.activeElement),
        );
        preview(focusedIndex >= 0 ? focusedIndex : selectedIndex);
      };
      cards.forEach((card, index) => {
        card.addEventListener("click", () => select(index));
        card.addEventListener("pointerenter", (event) => {
          if (event.pointerType !== "touch") preview(index);
        });
        card.addEventListener("focus", () => preview(index));
        card.addEventListener("focusout", () =>
          requestAnimationFrame(restorePreview),
        );
      });
      demo.addEventListener("pointerleave", restorePreview);
      select(selectedIndex);
    });

    const menuToggle = document.querySelector("[data-menu-toggle]");
    const siteNav = document.getElementById("site-nav");
    if (menuToggle && siteNav) {
      const setMenuOpen = (open) => {
        menuToggle.setAttribute("aria-expanded", String(open));
        menuToggle.setAttribute("aria-label", open ? "收起导航" : "打开导航");
        siteNav.classList.toggle("is-open", open);
      };
      menuToggle.addEventListener("click", () => {
        setMenuOpen(menuToggle.getAttribute("aria-expanded") !== "true");
      });
      siteNav.addEventListener("click", (event) => {
        if (event.target.closest("a")) setMenuOpen(false);
      });
      document.addEventListener("keydown", (event) => {
        if (
          event.key === "Escape" &&
          menuToggle.getAttribute("aria-expanded") === "true"
        ) {
          setMenuOpen(false);
          menuToggle.focus();
        }
      });
      setMenuOpen(false);
    }

    const languageNames = {
      rust: "Rust",
      sh: "终端",
      powershell: "PowerShell",
      cpp: "C++",
      cxx: "C++",
      cplusplus: "C++",
      cs: "C#",
      csharp: "C#",
      gdscript: "GDScript",
      gdshader: "Godot Shader",
      text: "TEXT",
      plaintext: "TEXT",
      json: "JSON",
      yaml: "YAML",
      yml: "YAML",
      html: "HTML",
      css: "CSS",
      js: "JavaScript",
      javascript: "JavaScript",
    };
    document.querySelectorAll(".prose pre").forEach((pre) => {
      if (pre.closest(".code-block")) return;
      const code = pre.querySelector("code") || pre;
      const languageContainer = code.closest('[class*="language-"]');
      const languageMatch =
        languageContainer &&
        languageContainer.className.match(/(?:^|\s)language-([\w#+.-]+)/);
      const language = languageMatch ? languageMatch[1].toLowerCase() : "text";
      const wrapper = document.createElement("div");
      wrapper.className = "code-block";
      const toolbar = document.createElement("div");
      toolbar.className = "code-toolbar";
      const label = document.createElement("span");
      label.className = "code-language";
      label.textContent = languageNames[language] || language.toUpperCase();
      const copy = document.createElement("button");
      copy.type = "button";
      copy.className = "copy-code";
      copy.textContent = "复制代码";
      copy.setAttribute("aria-label", "复制这段代码");
      const status = document.createElement("span");
      status.className = "copy-status";
      status.setAttribute("role", "status");
      status.setAttribute("aria-live", "polite");
      toolbar.append(label, copy);
      pre.before(wrapper);
      wrapper.append(toolbar, pre, status);
      let resetTimer;
      copy.addEventListener("click", async () => {
        window.clearTimeout(resetTimer);
        copy.disabled = true;
        try {
          if (!navigator.clipboard || !navigator.clipboard.writeText)
            throw new Error("Clipboard unavailable");
          await navigator.clipboard.writeText(code.textContent);
          copy.textContent = "已复制";
          status.textContent = "代码已复制到剪贴板";
        } catch (_error) {
          const selection = window.getSelection();
          if (selection) {
            const range = document.createRange();
            range.selectNodeContents(code);
            selection.removeAllRanges();
            selection.addRange(range);
          }
          copy.textContent = "已选中";
          status.textContent =
            "浏览器未允许自动复制，代码已选中，请按 Ctrl+C 或 Command+C 复制";
        } finally {
          copy.disabled = false;
          resetTimer = window.setTimeout(() => {
            copy.textContent = "复制代码";
            status.textContent = "";
          }, 2000);
        }
      });
    });

    const articleBody = document.querySelector(".article-body");
    const toc = document.querySelector("[data-toc]");
    if (articleBody && toc) {
      const headings = [...articleBody.querySelectorAll("h2, h3")];
      headings.forEach((heading, index) => {
        if (!heading.id) {
          const slug = heading.textContent
            .trim()
            .toLowerCase()
            .replace(/[^\p{L}\p{N}\s-]/gu, "")
            .replace(/\s+/g, "-")
            .replace(/-+/g, "-");
          const base = slug || `section-${index + 1}`;
          let candidate = base;
          let suffix = 2;
          while (document.getElementById(candidate))
            candidate = `${base}-${suffix++}`;
          heading.id = candidate;
        }
        const item = document.createElement("li");
        item.className =
          heading.tagName === "H3" ? "toc-level-3" : "toc-level-2";
        const link = document.createElement("a");
        link.href = `#${encodeURIComponent(heading.id)}`;
        link.textContent = heading.textContent.trim();
        item.append(link);
        toc.append(item);
      });
      const tocContainer = toc.closest(".toc");
      if (tocContainer) tocContainer.hidden = headings.length === 0;
    }

    const progress = document.querySelector("[data-reading-progress]");
    const backToTop = document.querySelector("[data-back-to-top]");
    if ((progress && articleBody) || backToTop) {
      let framePending = false;
      const updateScroll = () => {
        framePending = false;
        if (progress && articleBody) {
          const bounds = articleBody.getBoundingClientRect();
          const start = bounds.top + window.scrollY - 100;
          const distance = Math.max(
            1,
            bounds.height - window.innerHeight + 160,
          );
          const value = Math.max(
            0,
            Math.min(1, (window.scrollY - start) / distance),
          );
          progress.style.transform = `scaleX(${value})`;
        }
        if (backToTop) backToTop.hidden = window.scrollY < 600;
      };
      const requestUpdate = () => {
        if (!framePending) {
          framePending = true;
          requestAnimationFrame(updateScroll);
        }
      };
      window.addEventListener("scroll", requestUpdate, { passive: true });
      window.addEventListener("resize", requestUpdate, { passive: true });
      window.addEventListener("load", requestUpdate, { once: true });
      updateScroll();
      if (backToTop) {
        backToTop.addEventListener("click", (event) => {
          event.preventDefault();
          const reducedMotion = window.matchMedia(
            "(prefers-reduced-motion: reduce)",
          ).matches;
          window.scrollTo({
            top: 0,
            behavior: reducedMotion ? "auto" : "smooth",
          });
          const main = document.getElementById("main-content");
          if (main) {
            if (!main.hasAttribute("tabindex"))
              main.setAttribute("tabindex", "-1");
            main.focus({ preventScroll: true });
          }
        });
      }
    }
  });
})();
