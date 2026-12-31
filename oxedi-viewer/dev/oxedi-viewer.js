// node_modules/@lit/reactive-element/css-tag.js
var e = globalThis, t = e.ShadowRoot && (e.ShadyCSS === void 0 || e.ShadyCSS.nativeShadow) && "adoptedStyleSheets" in Document.prototype && "replace" in CSSStyleSheet.prototype, n = Symbol(), r = /* @__PURE__ */ new WeakMap(), i = class {
	constructor(e, t, r) {
		if (this._$cssResult$ = !0, r !== n) throw Error("CSSResult is not constructable. Use `unsafeCSS` or `css` instead.");
		this.cssText = e, this.t = t;
	}
	get styleSheet() {
		let e = this.o, n = this.t;
		if (t && e === void 0) {
			let t = n !== void 0 && n.length === 1;
			t && (e = r.get(n)), e === void 0 && ((this.o = e = new CSSStyleSheet()).replaceSync(this.cssText), t && r.set(n, e));
		}
		return e;
	}
	toString() {
		return this.cssText;
	}
}, a = (e) => new i(typeof e == "string" ? e : e + "", void 0, n), o = (n, r) => {
	if (t) n.adoptedStyleSheets = r.map((e) => e instanceof CSSStyleSheet ? e : e.styleSheet);
	else for (let t of r) {
		let r = document.createElement("style"), i = e.litNonce;
		i !== void 0 && r.setAttribute("nonce", i), r.textContent = t.cssText, n.appendChild(r);
	}
}, s = t ? (e) => e : (e) => e instanceof CSSStyleSheet ? ((e) => {
	let t = "";
	for (let n of e.cssRules) t += n.cssText;
	return a(t);
})(e) : e, { is: c, defineProperty: l, getOwnPropertyDescriptor: u, getOwnPropertyNames: d, getOwnPropertySymbols: f, getPrototypeOf: p } = Object, m = globalThis, ee = m.trustedTypes, te = ee ? ee.emptyScript : "", ne = m.reactiveElementPolyfillSupport, re = (e, t) => e, ie = {
	toAttribute(e, t) {
		switch (t) {
			case Boolean:
				e = e ? te : null;
				break;
			case Object:
			case Array: e = e == null ? e : JSON.stringify(e);
		}
		return e;
	},
	fromAttribute(e, t) {
		let n = e;
		switch (t) {
			case Boolean:
				n = e !== null;
				break;
			case Number:
				n = e === null ? null : Number(e);
				break;
			case Object:
			case Array: try {
				n = JSON.parse(e);
			} catch {
				n = null;
			}
		}
		return n;
	}
}, ae = (e, t) => !c(e, t), oe = {
	attribute: !0,
	type: String,
	converter: ie,
	reflect: !1,
	useDefault: !1,
	hasChanged: ae
};
Symbol.metadata ??= Symbol("metadata"), m.litPropertyMetadata ??= /* @__PURE__ */ new WeakMap();
var se = class extends HTMLElement {
	static addInitializer(e) {
		this._$Ei(), (this.l ??= []).push(e);
	}
	static get observedAttributes() {
		return this.finalize(), this._$Eh && [...this._$Eh.keys()];
	}
	static createProperty(e, t = oe) {
		if (t.state && (t.attribute = !1), this._$Ei(), this.prototype.hasOwnProperty(e) && ((t = Object.create(t)).wrapped = !0), this.elementProperties.set(e, t), !t.noAccessor) {
			let n = Symbol(), r = this.getPropertyDescriptor(e, n, t);
			r !== void 0 && l(this.prototype, e, r);
		}
	}
	static getPropertyDescriptor(e, t, n) {
		let { get: r, set: i } = u(this.prototype, e) ?? {
			get() {
				return this[t];
			},
			set(e) {
				this[t] = e;
			}
		};
		return {
			get: r,
			set(t) {
				let a = r?.call(this);
				i?.call(this, t), this.requestUpdate(e, a, n);
			},
			configurable: !0,
			enumerable: !0
		};
	}
	static getPropertyOptions(e) {
		return this.elementProperties.get(e) ?? oe;
	}
	static _$Ei() {
		if (this.hasOwnProperty(re("elementProperties"))) return;
		let e = p(this);
		e.finalize(), e.l !== void 0 && (this.l = [...e.l]), this.elementProperties = new Map(e.elementProperties);
	}
	static finalize() {
		if (this.hasOwnProperty(re("finalized"))) return;
		if (this.finalized = !0, this._$Ei(), this.hasOwnProperty(re("properties"))) {
			let e = this.properties, t = [...d(e), ...f(e)];
			for (let n of t) this.createProperty(n, e[n]);
		}
		let e = this[Symbol.metadata];
		if (e !== null) {
			let t = litPropertyMetadata.get(e);
			if (t !== void 0) for (let [e, n] of t) this.elementProperties.set(e, n);
		}
		this._$Eh = /* @__PURE__ */ new Map();
		for (let [e, t] of this.elementProperties) {
			let n = this._$Eu(e, t);
			n !== void 0 && this._$Eh.set(n, e);
		}
		this.elementStyles = this.finalizeStyles(this.styles);
	}
	static finalizeStyles(e) {
		let t = [];
		if (Array.isArray(e)) {
			let n = new Set(e.flat(1 / 0).reverse());
			for (let e of n) t.unshift(s(e));
		} else e !== void 0 && t.push(s(e));
		return t;
	}
	static _$Eu(e, t) {
		let n = t.attribute;
		return !1 === n ? void 0 : typeof n == "string" ? n : typeof e == "string" ? e.toLowerCase() : void 0;
	}
	constructor() {
		super(), this._$Ep = void 0, this.isUpdatePending = !1, this.hasUpdated = !1, this._$Em = null, this._$Ev();
	}
	_$Ev() {
		this._$ES = new Promise((e) => this.enableUpdating = e), this._$AL = /* @__PURE__ */ new Map(), this._$E_(), this.requestUpdate(), this.constructor.l?.forEach((e) => e(this));
	}
	addController(e) {
		(this._$EO ??= /* @__PURE__ */ new Set()).add(e), this.renderRoot !== void 0 && this.isConnected && e.hostConnected?.();
	}
	removeController(e) {
		this._$EO?.delete(e);
	}
	_$E_() {
		let e = /* @__PURE__ */ new Map(), t = this.constructor.elementProperties;
		for (let n of t.keys()) this.hasOwnProperty(n) && (e.set(n, this[n]), delete this[n]);
		e.size > 0 && (this._$Ep = e);
	}
	createRenderRoot() {
		let e = this.shadowRoot ?? this.attachShadow(this.constructor.shadowRootOptions);
		return o(e, this.constructor.elementStyles), e;
	}
	connectedCallback() {
		this.renderRoot ??= this.createRenderRoot(), this.enableUpdating(!0), this._$EO?.forEach((e) => e.hostConnected?.());
	}
	enableUpdating(e) {}
	disconnectedCallback() {
		this._$EO?.forEach((e) => e.hostDisconnected?.());
	}
	attributeChangedCallback(e, t, n) {
		this._$AK(e, n);
	}
	_$ET(e, t) {
		let n = this.constructor.elementProperties.get(e), r = this.constructor._$Eu(e, n);
		if (r !== void 0 && !0 === n.reflect) {
			let i = (n.converter?.toAttribute === void 0 ? ie : n.converter).toAttribute(t, n.type);
			this._$Em = e, i == null ? this.removeAttribute(r) : this.setAttribute(r, i), this._$Em = null;
		}
	}
	_$AK(e, t) {
		let n = this.constructor, r = n._$Eh.get(e);
		if (r !== void 0 && this._$Em !== r) {
			let e = n.getPropertyOptions(r), i = typeof e.converter == "function" ? { fromAttribute: e.converter } : e.converter?.fromAttribute === void 0 ? ie : e.converter;
			this._$Em = r;
			let a = i.fromAttribute(t, e.type);
			this[r] = a ?? this._$Ej?.get(r) ?? a, this._$Em = null;
		}
	}
	requestUpdate(e, t, n, r = !1, i) {
		if (e !== void 0) {
			let a = this.constructor;
			if (!1 === r && (i = this[e]), n ??= a.getPropertyOptions(e), !((n.hasChanged ?? ae)(i, t) || n.useDefault && n.reflect && i === this._$Ej?.get(e) && !this.hasAttribute(a._$Eu(e, n)))) return;
			this.C(e, t, n);
		}
		!1 === this.isUpdatePending && (this._$ES = this._$EP());
	}
	C(e, t, { useDefault: n, reflect: r, wrapped: i }, a) {
		n && !(this._$Ej ??= /* @__PURE__ */ new Map()).has(e) && (this._$Ej.set(e, a ?? t ?? this[e]), !0 !== i || a !== void 0) || (this._$AL.has(e) || (this.hasUpdated || n || (t = void 0), this._$AL.set(e, t)), !0 === r && this._$Em !== e && (this._$Eq ??= /* @__PURE__ */ new Set()).add(e));
	}
	async _$EP() {
		this.isUpdatePending = !0;
		try {
			await this._$ES;
		} catch (e) {
			Promise.reject(e);
		}
		let e = this.scheduleUpdate();
		return e != null && await e, !this.isUpdatePending;
	}
	scheduleUpdate() {
		return this.performUpdate();
	}
	performUpdate() {
		if (!this.isUpdatePending) return;
		if (!this.hasUpdated) {
			if (this.renderRoot ??= this.createRenderRoot(), this._$Ep) {
				for (let [e, t] of this._$Ep) this[e] = t;
				this._$Ep = void 0;
			}
			let e = this.constructor.elementProperties;
			if (e.size > 0) for (let [t, n] of e) {
				let { wrapped: e } = n, r = this[t];
				!0 !== e || this._$AL.has(t) || r === void 0 || this.C(t, void 0, n, r);
			}
		}
		let e = !1, t = this._$AL;
		try {
			(e = this.shouldUpdate(t)) ? (this.willUpdate(t), this._$EO?.forEach((e) => e.hostUpdate?.()), this.update(t)) : this._$EM();
		} catch (t) {
			throw e = !1, this._$EM(), t;
		}
		e && this._$AE(t);
	}
	willUpdate(e) {}
	_$AE(e) {
		this._$EO?.forEach((e) => e.hostUpdated?.()), this.hasUpdated || (this.hasUpdated = !0, this.firstUpdated(e)), this.updated(e);
	}
	_$EM() {
		this._$AL = /* @__PURE__ */ new Map(), this.isUpdatePending = !1;
	}
	get updateComplete() {
		return this.getUpdateComplete();
	}
	getUpdateComplete() {
		return this._$ES;
	}
	shouldUpdate(e) {
		return !0;
	}
	update(e) {
		this._$Eq &&= this._$Eq.forEach((e) => this._$ET(e, this[e])), this._$EM();
	}
	updated(e) {}
	firstUpdated(e) {}
};
se.elementStyles = [], se.shadowRootOptions = { mode: "open" }, se[re("elementProperties")] = /* @__PURE__ */ new Map(), se[re("finalized")] = /* @__PURE__ */ new Map(), ne?.({ ReactiveElement: se }), (m.reactiveElementVersions ??= []).push("2.1.2");
// node_modules/lit-html/lit-html.js
var ce = globalThis, le = (e) => e, ue = ce.trustedTypes, de = ue ? ue.createPolicy("lit-html", { createHTML: (e) => e }) : void 0, fe = "$lit$", pe = `lit$${Math.random().toFixed(9).slice(2)}$`, me = "?" + pe, he = `<${me}>`, ge = document, _e = () => ge.createComment(""), ve = (e) => e === null || typeof e != "object" && typeof e != "function", ye = Array.isArray, be = (e) => ye(e) || typeof e?.[Symbol.iterator] == "function", xe = "[ 	\n\f\r]", Se = /<(?:(!--|\/[^a-zA-Z])|(\/?[a-zA-Z][^>\s]*)|(\/?$))/g, Ce = /-->/g, we = />/g, Te = RegExp(`>|${xe}(?:([^\\s"'>=/]+)(${xe}*=${xe}*(?:[^ 	
\r"'\`<>=]|("|')|))|$)`, "g"), Ee = /'/g, et = /"/g, tt = /^(?:script|style|textarea|title)$/i, nt = (e) => (t, ...n) => ({
	_$litType$: e,
	strings: t,
	values: n
}), h = nt(1), rt = nt(2), it = Symbol.for("lit-noChange"), g = Symbol.for("lit-nothing"), at = /* @__PURE__ */ new WeakMap(), ot = ge.createTreeWalker(ge, 129);
function st(e, t) {
	if (!ye(e) || !e.hasOwnProperty("raw")) throw Error("invalid template strings array");
	return de === void 0 ? t : de.createHTML(t);
}
var ct = (e, t) => {
	let n = e.length - 1, r = [], i, a = t === 2 ? "<svg>" : t === 3 ? "<math>" : "", o = Se;
	for (let t = 0; t < n; t++) {
		let n = e[t], s, c, l = -1, u = 0;
		for (; u < n.length && (o.lastIndex = u, (c = o.exec(n)) !== null);) u = o.lastIndex, o === Se ? c[1] === "!--" ? o = Ce : c[1] === void 0 ? c[2] === void 0 ? c[3] !== void 0 && (o = Te) : (tt.test(c[2]) && (i = RegExp("</" + c[2], "g")), o = Te) : o = we : o === Te ? c[0] === ">" ? (o = i ?? Se, l = -1) : c[1] === void 0 ? l = -2 : (l = o.lastIndex - c[2].length, s = c[1], o = c[3] === void 0 ? Te : c[3] === "\"" ? et : Ee) : o === et || o === Ee ? o = Te : o === Ce || o === we ? o = Se : (o = Te, i = void 0);
		let d = o === Te && e[t + 1].startsWith("/>") ? " " : "";
		a += o === Se ? n + he : l >= 0 ? (r.push(s), n.slice(0, l) + fe + n.slice(l) + pe + d) : n + pe + (l === -2 ? t : d);
	}
	return [st(e, a + (e[n] || "<?>") + (t === 2 ? "</svg>" : t === 3 ? "</math>" : "")), r];
}, lt = class e {
	constructor({ strings: t, _$litType$: n }, r) {
		let i;
		this.parts = [];
		let a = 0, o = 0, s = t.length - 1, c = this.parts, [l, u] = ct(t, n);
		if (this.el = e.createElement(l, r), ot.currentNode = this.el.content, n === 2 || n === 3) {
			let e = this.el.content.firstChild;
			e.replaceWith(...e.childNodes);
		}
		for (; (i = ot.nextNode()) !== null && c.length < s;) {
			if (i.nodeType === 1) {
				if (i.hasAttributes()) for (let e of i.getAttributeNames()) if (e.endsWith(fe)) {
					let t = u[o++], n = i.getAttribute(e).split(pe), r = /([.?@])?(.*)/.exec(t);
					c.push({
						type: 1,
						index: a,
						name: r[2],
						strings: n,
						ctor: r[1] === "." ? mt : r[1] === "?" ? ht : r[1] === "@" ? gt : pt
					}), i.removeAttribute(e);
				} else e.startsWith(pe) && (c.push({
					type: 6,
					index: a
				}), i.removeAttribute(e));
				if (tt.test(i.tagName)) {
					let e = i.textContent.split(pe), t = e.length - 1;
					if (t > 0) {
						i.textContent = ue ? ue.emptyScript : "";
						for (let n = 0; n < t; n++) i.append(e[n], _e()), ot.nextNode(), c.push({
							type: 2,
							index: ++a
						});
						i.append(e[t], _e());
					}
				}
			} else if (i.nodeType === 8) {
				if (i.data === me) c.push({
					type: 2,
					index: a
				});
				else {
					let e = -1;
					for (; (e = i.data.indexOf(pe, e + 1)) !== -1;) c.push({
						type: 7,
						index: a
					}), e += pe.length - 1;
				}
			}
			a++;
		}
	}
	static createElement(e, t) {
		let n = ge.createElement("template");
		return n.innerHTML = e, n;
	}
};
function ut(e, t, n = e, r) {
	if (t === it) return t;
	let i = r === void 0 ? n._$Cl : n._$Co?.[r], a = ve(t) ? void 0 : t._$litDirective$;
	return i?.constructor !== a && (i?._$AO?.(!1), a === void 0 ? i = void 0 : (i = new a(e))._$AT(e, n, r), r === void 0 ? n._$Cl = i : (n._$Co ??= [])[r] = i), i !== void 0 && (t = ut(e, i._$AS(e, t.values), i, r)), t;
}
var dt = class {
	constructor(e, t) {
		this._$AV = [], this._$AN = void 0, this._$AD = e, this._$AM = t;
	}
	get parentNode() {
		return this._$AM.parentNode;
	}
	get _$AU() {
		return this._$AM._$AU;
	}
	u(e) {
		let { el: { content: t }, parts: n } = this._$AD, r = (e?.creationScope ?? ge).importNode(t, !0);
		ot.currentNode = r;
		let i = ot.nextNode(), a = 0, o = 0, s = n[0];
		for (; s !== void 0;) {
			if (a === s.index) {
				let t;
				s.type === 2 ? t = new ft(i, i.nextSibling, this, e) : s.type === 1 ? t = new s.ctor(i, s.name, s.strings, this, e) : s.type === 6 && (t = new _t(i, this, e)), this._$AV.push(t), s = n[++o];
			}
			a !== s?.index && (i = ot.nextNode(), a++);
		}
		return ot.currentNode = ge, r;
	}
	p(e) {
		let t = 0;
		for (let n of this._$AV) n !== void 0 && (n.strings === void 0 ? n._$AI(e[t]) : (n._$AI(e, n, t), t += n.strings.length - 2)), t++;
	}
}, ft = class e {
	get _$AU() {
		return this._$AM?._$AU ?? this._$Cv;
	}
	constructor(e, t, n, r) {
		this.type = 2, this._$AH = g, this._$AN = void 0, this._$AA = e, this._$AB = t, this._$AM = n, this.options = r, this._$Cv = r?.isConnected ?? !0;
	}
	get parentNode() {
		let e = this._$AA.parentNode, t = this._$AM;
		return t !== void 0 && e?.nodeType === 11 && (e = t.parentNode), e;
	}
	get startNode() {
		return this._$AA;
	}
	get endNode() {
		return this._$AB;
	}
	_$AI(e, t = this) {
		e = ut(this, e, t), ve(e) ? e === g || e == null || e === "" ? (this._$AH !== g && this._$AR(), this._$AH = g) : e !== this._$AH && e !== it && this._(e) : e._$litType$ === void 0 ? e.nodeType === void 0 ? be(e) ? this.k(e) : this._(e) : this.T(e) : this.$(e);
	}
	O(e) {
		return this._$AA.parentNode.insertBefore(e, this._$AB);
	}
	T(e) {
		this._$AH !== e && (this._$AR(), this._$AH = this.O(e));
	}
	_(e) {
		this._$AH !== g && ve(this._$AH) ? this._$AA.nextSibling.data = e : this.T(ge.createTextNode(e)), this._$AH = e;
	}
	$(e) {
		let { values: t, _$litType$: n } = e, r = typeof n == "number" ? this._$AC(e) : (n.el === void 0 && (n.el = lt.createElement(st(n.h, n.h[0]), this.options)), n);
		if (this._$AH?._$AD === r) this._$AH.p(t);
		else {
			let e = new dt(r, this), n = e.u(this.options);
			e.p(t), this.T(n), this._$AH = e;
		}
	}
	_$AC(e) {
		let t = at.get(e.strings);
		return t === void 0 && at.set(e.strings, t = new lt(e)), t;
	}
	k(t) {
		ye(this._$AH) || (this._$AH = [], this._$AR());
		let n = this._$AH, r, i = 0;
		for (let a of t) i === n.length ? n.push(r = new e(this.O(_e()), this.O(_e()), this, this.options)) : r = n[i], r._$AI(a), i++;
		i < n.length && (this._$AR(r && r._$AB.nextSibling, i), n.length = i);
	}
	_$AR(e = this._$AA.nextSibling, t) {
		for (this._$AP?.(!1, !0, t); e !== this._$AB;) {
			let t = le(e).nextSibling;
			le(e).remove(), e = t;
		}
	}
	setConnected(e) {
		this._$AM === void 0 && (this._$Cv = e, this._$AP?.(e));
	}
}, pt = class {
	get tagName() {
		return this.element.tagName;
	}
	get _$AU() {
		return this._$AM._$AU;
	}
	constructor(e, t, n, r, i) {
		this.type = 1, this._$AH = g, this._$AN = void 0, this.element = e, this.name = t, this._$AM = r, this.options = i, n.length > 2 || n[0] !== "" || n[1] !== "" ? (this._$AH = Array(n.length - 1).fill(/* @__PURE__ */ new String()), this.strings = n) : this._$AH = g;
	}
	_$AI(e, t = this, n, r) {
		let i = this.strings, a = !1;
		if (i === void 0) e = ut(this, e, t, 0), (a = !ve(e) || e !== this._$AH && e !== it) && (this._$AH = e);
		else {
			let r = e, o, s;
			for (e = i[0], o = 0; o < i.length - 1; o++) (s = ut(this, r[n + o], t, o)) === it && (s = this._$AH[o]), a ||= !ve(s) || s !== this._$AH[o], s === g ? e = g : e !== g && (e += (s ?? "") + i[o + 1]), this._$AH[o] = s;
		}
		a && !r && this.j(e);
	}
	j(e) {
		e === g ? this.element.removeAttribute(this.name) : this.element.setAttribute(this.name, e ?? "");
	}
}, mt = class extends pt {
	constructor() {
		super(...arguments), this.type = 3;
	}
	j(e) {
		this.element[this.name] = e === g ? void 0 : e;
	}
}, ht = class extends pt {
	constructor() {
		super(...arguments), this.type = 4;
	}
	j(e) {
		this.element.toggleAttribute(this.name, !!e && e !== g);
	}
}, gt = class extends pt {
	constructor(e, t, n, r, i) {
		super(e, t, n, r, i), this.type = 5;
	}
	_$AI(e, t = this) {
		if ((e = ut(this, e, t, 0) ?? g) === it) return;
		let n = this._$AH, r = e === g && n !== g || e.capture !== n.capture || e.once !== n.once || e.passive !== n.passive, i = e !== g && (n === g || r);
		r && this.element.removeEventListener(this.name, this, n), i && this.element.addEventListener(this.name, this, e), this._$AH = e;
	}
	handleEvent(e) {
		typeof this._$AH == "function" ? this._$AH.call(this.options?.host ?? this.element, e) : this._$AH.handleEvent(e);
	}
}, _t = class {
	constructor(e, t, n) {
		this.element = e, this.type = 6, this._$AN = void 0, this._$AM = t, this.options = n;
	}
	get _$AU() {
		return this._$AM._$AU;
	}
	_$AI(e) {
		ut(this, e);
	}
}, vt = {
	M: fe,
	P: pe,
	A: me,
	C: 1,
	L: ct,
	R: dt,
	D: be,
	V: ut,
	I: ft,
	H: pt,
	N: ht,
	U: gt,
	B: mt,
	F: _t
};
(0, ce.litHtmlPolyfillSupport)?.(lt, ft), (ce.litHtmlVersions ??= []).push("3.3.3");
var yt = (e, t, n) => {
	let r = n?.renderBefore ?? t, i = r._$litPart$;
	if (i === void 0) {
		let e = n?.renderBefore ?? null;
		r._$litPart$ = i = new ft(t.insertBefore(_e(), e), e, void 0, n ?? {});
	}
	return i._$AI(e), i;
}, bt = globalThis, _ = class extends se {
	constructor() {
		super(...arguments), this.renderOptions = { host: this }, this._$Do = void 0;
	}
	createRenderRoot() {
		let e = super.createRenderRoot();
		return this.renderOptions.renderBefore ??= e.firstChild, e;
	}
	update(e) {
		let t = this.render();
		this.hasUpdated || (this.renderOptions.isConnected = this.isConnected), super.update(e), this._$Do = yt(t, this.renderRoot, this.renderOptions);
	}
	connectedCallback() {
		super.connectedCallback(), this._$Do?.setConnected(!0);
	}
	disconnectedCallback() {
		super.disconnectedCallback(), this._$Do?.setConnected(!1);
	}
	render() {
		return it;
	}
};
_._$litElement$ = !0, _.finalized = !0, bt.litElementHydrateSupport?.({ LitElement: _ }), (0, bt.litElementPolyfillSupport)?.({ LitElement: _ }), (bt.litElementVersions ??= []).push("4.2.2");
// src/components/checks.ts
function xt(e, t, n) {
	return t.find((t) => t === e) ?? n;
}
var St = class {
	message;
	reported = !1;
	constructor(e) {
		this.message = e;
	}
	check(e) {
		e && !this.reported && console.error(this.message), this.reported = e;
	}
}, Ct = a(".visually-hidden{clip-path:inset(50%);white-space:nowrap;width:1px;height:1px;position:absolute;overflow:hidden}");
// node_modules/tslib/tslib.es6.mjs
function v(e, t, n, r) {
	return new (n ||= Promise)(function(i, a) {
		function o(e) {
			try {
				c(r.next(e));
			} catch (e) {
				a(e);
			}
		}
		function s(e) {
			try {
				c(r.throw(e));
			} catch (e) {
				a(e);
			}
		}
		function c(e) {
			e.done ? i(e.value) : function(e) {
				return e instanceof n ? e : new n(function(t) {
					t(e);
				});
			}(e.value).then(o, s);
		}
		c((r = r.apply(e, t || [])).next());
	});
}
function wt(e) {
	var t = typeof Symbol == "function" && Symbol.iterator, n = t && e[t], r = 0;
	if (n) return n.call(e);
	if (e && typeof e.length == "number") return { next: function() {
		return e && r >= e.length && (e = void 0), {
			value: e && e[r++],
			done: !e
		};
	} };
	throw TypeError(t ? "Object is not iterable." : "Symbol.iterator is not defined.");
}
function y(e) {
	return this instanceof y ? (this.v = e, this) : new y(e);
}
function Tt(e, t, n) {
	if (!Symbol.asyncIterator) throw TypeError("Symbol.asyncIterator is not defined.");
	var r = n.apply(e, t || []), i, a = [];
	return i = Object.create((typeof AsyncIterator == "function" ? AsyncIterator : Object).prototype), o("next"), o("throw"), o("return", function(e) {
		return function(t) {
			return Promise.resolve(t).then(e, u);
		};
	}), i[Symbol.asyncIterator] = function() {
		return this;
	}, i;
	function o(e, t) {
		r[e] && (i[e] = function(t) {
			return new Promise(function(n, r) {
				a.push([
					e,
					t,
					n,
					r
				]) > 1 || s(e, t);
			});
		}, t && (i[e] = t(i[e])));
	}
	function s(e, t) {
		try {
			c(r[e](t));
		} catch (e) {
			d(a[0][3], e);
		}
	}
	function c(e) {
		e.value instanceof y ? Promise.resolve(e.value.v).then(l, u) : d(a[0][2], e);
	}
	function l(e) {
		s("next", e);
	}
	function u(e) {
		s("throw", e);
	}
	function d(e, t) {
		e(t), a.shift(), a.length && s(a[0][0], a[0][1]);
	}
}
function Et(e) {
	var t = {}, n;
	return r("next"), r("throw", function(e) {
		throw e;
	}), r("return"), t[Symbol.iterator] = function() {
		return this;
	}, t;
	function r(r, i) {
		t[r] = e[r] ? function(t) {
			return (n = !n) ? {
				value: y(e[r](t)),
				done: !1
			} : i ? i(t) : t;
		} : i;
	}
}
function en(e) {
	if (!Symbol.asyncIterator) throw TypeError("Symbol.asyncIterator is not defined.");
	var t = e[Symbol.asyncIterator], n;
	return t ? t.call(e) : (e = typeof wt == "function" ? wt(e) : e[Symbol.iterator](), n = {}, r("next"), r("throw"), r("return"), n[Symbol.asyncIterator] = function() {
		return this;
	}, n);
	function r(t) {
		n[t] = e[t] && function(n) {
			return new Promise(function(r, i) {
				n = e[t](n), function(e, t, n, r) {
					Promise.resolve(r).then(function(t) {
						e({
							value: t,
							done: n
						});
					}, t);
				}(r, i, n.done, n.value);
			});
		};
	}
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/util/utf8.mjs
var tn = new TextDecoder("utf-8"), nn = (e) => tn.decode(e), rn = new TextEncoder(), an = (e) => rn.encode(e), on = (e) => typeof e == "number", sn = (e) => typeof e == "boolean", b = (e) => typeof e == "function", cn = (e) => e != null && Object(e) === e, ln = (e) => cn(e) && b(e.then), un = (e) => cn(e) && b(e[Symbol.iterator]), dn = (e) => cn(e) && b(e[Symbol.asyncIterator]), fn = (e) => cn(e) && cn(e.schema), pn = (e) => cn(e) && "done" in e && "value" in e, mn = (e) => cn(e) && b(e.stat) && on(e.fd), hn = (e) => cn(e) && vn(e.body), gn = (e) => "_getDOMStream" in e && "_getNodeStream" in e, _n = (e) => cn(e) && b(e.abort) && b(e.getWriter) && !gn(e), vn = (e) => cn(e) && b(e.cancel) && b(e.getReader) && !gn(e), yn = (e) => cn(e) && b(e.end) && b(e.write) && sn(e.writable) && !gn(e), bn = (e) => cn(e) && b(e.read) && b(e.pipe) && sn(e.readable) && !gn(e), xn = (e) => cn(e) && b(e.clear) && b(e.bytes) && b(e.position) && b(e.setPosition) && b(e.capacity) && b(e.getBufferIdentifier) && b(e.createLong), Sn = typeof SharedArrayBuffer < "u" ? SharedArrayBuffer : ArrayBuffer;
function Cn(e) {
	let t = e[0] ? [e[0]] : [], n, r, i, a;
	for (let o, s, c = 0, l = 0, u = e.length; ++c < u;) o = t[l], s = e[c], !o || !s || o.buffer !== s.buffer || s.byteOffset < o.byteOffset ? s && (t[++l] = s) : ({byteOffset: n, byteLength: i} = o, {byteOffset: r, byteLength: a} = s, n + i < r || r + a < n ? s && (t[++l] = s) : t[l] = new Uint8Array(o.buffer, n, r - n + a));
	return t;
}
function wn(e, t, n = 0, r = t.byteLength) {
	let i = e.byteLength, a = new Uint8Array(e.buffer, e.byteOffset, i), o = new Uint8Array(t.buffer, t.byteOffset, Math.min(r, i));
	return a.set(o, n), e;
}
function Tn(e, t) {
	let n = Cn(e), r = n.reduce((e, t) => e + t.byteLength, 0), i, a, o, s = 0, c = -1, l = Math.min(t || 1e400, r);
	for (let e = n.length; ++c < e;) {
		if (i = n[c], a = i.subarray(0, Math.min(i.length, l - s)), l <= s + a.length) {
			a.length < i.length ? n[c] = i.subarray(a.length) : a.length === i.length && c++, o ? wn(o, a, s) : o = a;
			break;
		}
		wn(o ||= new Uint8Array(l), a, s), s += a.length;
	}
	return [
		o || /* @__PURE__ */ new Uint8Array(),
		n.slice(c),
		r - (o ? o.byteLength : 0)
	];
}
function x(e, t) {
	let n = pn(t) ? t.value : t;
	return n instanceof e ? e === Uint8Array ? new e(n.buffer, n.byteOffset, n.byteLength) : n : n ? (typeof n == "string" && (n = an(n)), n instanceof ArrayBuffer || n instanceof Sn ? new e(n) : xn(n) ? x(e, n.bytes()) : ArrayBuffer.isView(n) ? n.byteLength <= 0 ? new e(0) : new e(n.buffer, n.byteOffset, n.byteLength / e.BYTES_PER_ELEMENT) : e.from(n)) : new e(0);
}
var En = (e) => x(Int32Array, e), er = (e) => x(BigInt64Array, e), S = (e) => x(Uint8Array, e), tr = (e) => (e.next(), e);
function* nr(e, t) {
	let n = function* (e) {
		yield e;
	};
	return yield* tr((function* (t) {
		let n = null;
		do
			n = t.next(yield x(e, n));
		while (!n.done);
	})((typeof t == "string" || ArrayBuffer.isView(t) || t instanceof ArrayBuffer || t instanceof Sn ? n(t) : un(t) ? t : n(t))[Symbol.iterator]())), new e();
}
var rr = (e) => nr(Uint8Array, e);
function ir(e, t) {
	return Tt(this, arguments, function* () {
		if (ln(t)) return yield y(yield y(yield* Et(en(ir(e, yield y(t))))));
		let n = function(e) {
			return Tt(this, arguments, function* () {
				yield yield y(yield y(e));
			});
		};
		return yield y(yield* Et(en(tr((function(t) {
			return Tt(this, arguments, function* () {
				let n = null;
				do
					n = yield y(t.next(yield yield y(x(e, n))));
				while (!n.done);
			});
		})((typeof t == "string" || ArrayBuffer.isView(t) || t instanceof ArrayBuffer || t instanceof Sn ? n(t) : un(t) ? function(e) {
			return Tt(this, arguments, function* () {
				yield y(yield* Et(en(tr((function* (e) {
					let t = null;
					do
						t = e.next(yield t?.value);
					while (!t.done);
				})(e[Symbol.iterator]())))));
			});
		}(t) : dn(t) ? t : n(t))[Symbol.asyncIterator]()))))), yield y(new e());
	});
}
var ar = (e) => ir(Uint8Array, e);
function or(e, t, n) {
	if (e !== 0) {
		n = n.slice(0, t);
		for (let t = -1, r = n.length; ++t < r;) n[t] += e;
	}
	return n.subarray(0, t);
}
function sr(e, t) {
	let n = 0, r = e.length;
	if (r !== t.length) return !1;
	if (r > 0) do
		if (e[n] !== t[n]) return !1;
	while (++n < r);
	return !0;
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/io/adapters.mjs
var cr = {
	fromIterable(e) {
		return lr(ur(e));
	},
	fromAsyncIterable(e) {
		return lr(dr(e));
	},
	fromDOMStream(e) {
		return lr(fr(e));
	},
	fromNodeStream(e) {
		return lr(hr(e));
	},
	toDOMStream(e, t) {
		throw Error("\"toDOMStream\" not available in this environment");
	},
	toNodeStream(e, t) {
		throw Error("\"toNodeStream\" not available in this environment");
	}
}, lr = (e) => (e.next(), e);
function* ur(e) {
	let t, n = !1, r = [], i, a, o, s = 0;
	function c() {
		return a === "peek" ? Tn(r, o)[0] : ([i, r, s] = Tn(r, o), i);
	}
	({cmd: a, size: o} = (yield null) || {
		cmd: "read",
		size: 0
	});
	let l = rr(e)[Symbol.iterator]();
	try {
		do
			if ({done: t, value: i} = Number.isNaN(o - s) ? l.next() : l.next(o - s), !t && i.byteLength > 0 && (r.push(i), s += i.byteLength), t || o <= s) do
				({cmd: a, size: o} = yield c());
			while (o < s);
		while (!t);
	} catch (e) {
		(n = !0) && typeof l.throw == "function" && l.throw(e);
	} finally {
		n === !1 && typeof l.return == "function" && l.return(null);
	}
	return null;
}
function dr(e) {
	return Tt(this, arguments, function* () {
		let t, n = !1, r = [], i, a, o, s = 0;
		function c() {
			return a === "peek" ? Tn(r, o)[0] : ([i, r, s] = Tn(r, o), i);
		}
		({cmd: a, size: o} = (yield yield y(null)) || {
			cmd: "read",
			size: 0
		});
		let l = ar(e)[Symbol.asyncIterator]();
		try {
			do
				if ({done: t, value: i} = Number.isNaN(o - s) ? yield y(l.next()) : yield y(l.next(o - s)), !t && i.byteLength > 0 && (r.push(i), s += i.byteLength), t || o <= s) do
					({cmd: a, size: o} = yield yield y(c()));
				while (o < s);
			while (!t);
		} catch (e) {
			(n = !0) && typeof l.throw == "function" && (yield y(l.throw(e)));
		} finally {
			n === !1 && typeof l.return == "function" && (yield y(l.return(/* @__PURE__ */ new Uint8Array())));
		}
		return yield y(null);
	});
}
function fr(e) {
	return Tt(this, arguments, function* () {
		let t = !1, n = !1, r = [], i, a, o, s = 0;
		function c() {
			return a === "peek" ? Tn(r, o)[0] : ([i, r, s] = Tn(r, o), i);
		}
		({cmd: a, size: o} = (yield yield y(null)) || {
			cmd: "read",
			size: 0
		});
		let l = new pr(e);
		try {
			do
				if ({done: t, value: i} = Number.isNaN(o - s) ? yield y(l.read()) : yield y(l.read(o - s)), !t && i.byteLength > 0 && (r.push(S(i)), s += i.byteLength), t || o <= s) do
					({cmd: a, size: o} = yield yield y(c()));
				while (o < s);
			while (!t);
		} catch (e) {
			(n = !0) && (yield y(l.cancel(e)));
		} finally {
			n === !1 ? yield y(l.cancel()) : e.locked && l.releaseLock();
		}
		return yield y(null);
	});
}
var pr = class {
	constructor(e) {
		this.source = e, this.reader = null, this.reader = this.source.getReader(), this.reader.closed.catch(() => {});
	}
	get closed() {
		return this.reader ? this.reader.closed.catch(() => {}) : Promise.resolve();
	}
	releaseLock() {
		this.reader && this.reader.releaseLock(), this.reader = null;
	}
	cancel(e) {
		return v(this, void 0, void 0, function* () {
			let { reader: t, source: n } = this;
			t && (yield t.cancel(e).catch(() => {})), n && n.locked && this.releaseLock();
		});
	}
	read(e) {
		return v(this, void 0, void 0, function* () {
			if (e === 0) return {
				done: this.reader == null,
				value: /* @__PURE__ */ new Uint8Array()
			};
			let t = yield this.reader.read();
			return !t.done && (t.value = S(t)), t;
		});
	}
}, mr = (e, t) => {
	let n = (e) => r([t, e]), r;
	return [
		t,
		n,
		new Promise((i) => (r = i) && e.once(t, n))
	];
};
function hr(e) {
	return Tt(this, arguments, function* () {
		let t = [], n = "error", r = !1, i = null, a, o, s = 0, c = [], l;
		function u() {
			return a === "peek" ? Tn(c, o)[0] : ([l, c, s] = Tn(c, o), l);
		}
		if ({cmd: a, size: o} = (yield yield y(null)) || {
			cmd: "read",
			size: 0
		}, e.isTTY) return yield yield y(/* @__PURE__ */ new Uint8Array()), yield y(null);
		try {
			t[0] = mr(e, "end"), t[1] = mr(e, "error");
			do {
				if (t[2] = mr(e, "readable"), [n, i] = yield y(Promise.race(t.map((e) => e[2]))), n === "error") break;
				if ((r = n === "end") || (Number.isFinite(o - s) ? (l = S(e.read(o - s))).byteLength < o - s && (l = S(e.read())) : l = S(e.read()), l.byteLength > 0 && (c.push(l), s += l.byteLength)), r || o <= s) do
					({cmd: a, size: o} = yield yield y(u()));
				while (o < s);
			} while (!r);
		} finally {
			yield y(d(t, n === "error" ? i : null));
		}
		return yield y(null);
		function d(t, n) {
			return l = c = null, new Promise((r, i) => {
				for (let [n, r] of t) e.off(n, r);
				try {
					let t = e.destroy;
					t && t.call(e, n), n = void 0;
				} catch (e) {
					n = e || n;
				} finally {
					n == null ? r() : i(n);
				}
			});
		}
	});
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/fb/metadata-version.mjs
var C;
{
	let e = C ||= {};
	e[e.V1 = 0] = "V1", e[e.V2 = 1] = "V2", e[e.V3 = 2] = "V3", e[e.V4 = 3] = "V4", e[e.V5 = 4] = "V5";
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/fb/union-mode.mjs
var w;
{
	let e = w ||= {};
	e[e.Sparse = 0] = "Sparse", e[e.Dense = 1] = "Dense";
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/fb/precision.mjs
var T;
{
	let e = T ||= {};
	e[e.HALF = 0] = "HALF", e[e.SINGLE = 1] = "SINGLE", e[e.DOUBLE = 2] = "DOUBLE";
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/fb/date-unit.mjs
var gr;
{
	let e = gr ||= {};
	e[e.DAY = 0] = "DAY", e[e.MILLISECOND = 1] = "MILLISECOND";
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/fb/time-unit.mjs
var E;
{
	let e = E ||= {};
	e[e.SECOND = 0] = "SECOND", e[e.MILLISECOND = 1] = "MILLISECOND", e[e.MICROSECOND = 2] = "MICROSECOND", e[e.NANOSECOND = 3] = "NANOSECOND";
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/fb/interval-unit.mjs
var _r;
{
	let e = _r ||= {};
	e[e.YEAR_MONTH = 0] = "YEAR_MONTH", e[e.DAY_TIME = 1] = "DAY_TIME", e[e.MONTH_DAY_NANO = 2] = "MONTH_DAY_NANO";
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/node_modules/flatbuffers/mjs/utils.js
var vr = /* @__PURE__ */ new Int32Array(2), yr = new Float32Array(vr.buffer), br = new Float64Array(vr.buffer), xr = new Uint16Array(new Uint8Array([1, 0]).buffer)[0] === 1, Sr;
{
	let e = Sr ||= {};
	e[e.UTF8_BYTES = 1] = "UTF8_BYTES", e[e.UTF16_STRING = 2] = "UTF16_STRING";
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/node_modules/flatbuffers/mjs/byte-buffer.js
var Cr = class e {
	constructor(e) {
		this.bytes_ = e, this.position_ = 0, this.text_decoder_ = new TextDecoder();
	}
	static allocate(t) {
		return new e(new Uint8Array(t));
	}
	clear() {
		this.position_ = 0;
	}
	bytes() {
		return this.bytes_;
	}
	position() {
		return this.position_;
	}
	setPosition(e) {
		this.position_ = e;
	}
	capacity() {
		return this.bytes_.length;
	}
	readInt8(e) {
		return this.readUint8(e) << 24 >> 24;
	}
	readUint8(e) {
		return this.bytes_[e];
	}
	readInt16(e) {
		return this.readUint16(e) << 16 >> 16;
	}
	readUint16(e) {
		return this.bytes_[e] | this.bytes_[e + 1] << 8;
	}
	readInt32(e) {
		return this.bytes_[e] | this.bytes_[e + 1] << 8 | this.bytes_[e + 2] << 16 | this.bytes_[e + 3] << 24;
	}
	readUint32(e) {
		return this.readInt32(e) >>> 0;
	}
	readInt64(e) {
		return BigInt.asIntN(64, BigInt(this.readUint32(e)) + (BigInt(this.readUint32(e + 4)) << BigInt(32)));
	}
	readUint64(e) {
		return BigInt.asUintN(64, BigInt(this.readUint32(e)) + (BigInt(this.readUint32(e + 4)) << BigInt(32)));
	}
	readFloat32(e) {
		return vr[0] = this.readInt32(e), yr[0];
	}
	readFloat64(e) {
		return vr[+!xr] = this.readInt32(e), vr[+!!xr] = this.readInt32(e + 4), br[0];
	}
	writeInt8(e, t) {
		this.bytes_[e] = t;
	}
	writeUint8(e, t) {
		this.bytes_[e] = t;
	}
	writeInt16(e, t) {
		this.bytes_[e] = t, this.bytes_[e + 1] = t >> 8;
	}
	writeUint16(e, t) {
		this.bytes_[e] = t, this.bytes_[e + 1] = t >> 8;
	}
	writeInt32(e, t) {
		this.bytes_[e] = t, this.bytes_[e + 1] = t >> 8, this.bytes_[e + 2] = t >> 16, this.bytes_[e + 3] = t >> 24;
	}
	writeUint32(e, t) {
		this.bytes_[e] = t, this.bytes_[e + 1] = t >> 8, this.bytes_[e + 2] = t >> 16, this.bytes_[e + 3] = t >> 24;
	}
	writeInt64(e, t) {
		this.writeInt32(e, Number(BigInt.asIntN(32, t))), this.writeInt32(e + 4, Number(BigInt.asIntN(32, t >> BigInt(32))));
	}
	writeUint64(e, t) {
		this.writeUint32(e, Number(BigInt.asUintN(32, t))), this.writeUint32(e + 4, Number(BigInt.asUintN(32, t >> BigInt(32))));
	}
	writeFloat32(e, t) {
		yr[0] = t, this.writeInt32(e, vr[0]);
	}
	writeFloat64(e, t) {
		br[0] = t, this.writeInt32(e, vr[+!xr]), this.writeInt32(e + 4, vr[+!!xr]);
	}
	getBufferIdentifier() {
		if (this.bytes_.length < this.position_ + 4 + 4) throw Error("FlatBuffers: ByteBuffer is too short to contain an identifier.");
		let e = "";
		for (let t = 0; t < 4; t++) e += String.fromCharCode(this.readInt8(this.position_ + 4 + t));
		return e;
	}
	__offset(e, t) {
		let n = e - this.readInt32(e);
		return t < this.readInt16(n) ? this.readInt16(n + t) : 0;
	}
	__union(e, t) {
		return e.bb_pos = t + this.readInt32(t), e.bb = this, e;
	}
	__string(e, t) {
		e += this.readInt32(e);
		let n = this.readInt32(e);
		e += 4;
		let r = this.bytes_.subarray(e, e + n);
		return t === Sr.UTF8_BYTES ? r : this.text_decoder_.decode(r);
	}
	__union_with_string(e, t) {
		return typeof e == "string" ? this.__string(t) : this.__union(e, t);
	}
	__indirect(e) {
		return e + this.readInt32(e);
	}
	__vector(e) {
		return e + this.readInt32(e) + 4;
	}
	__vector_len(e) {
		return this.readInt32(e + this.readInt32(e));
	}
	__has_identifier(e) {
		if (e.length != 4) throw Error("FlatBuffers: file identifier must be length 4");
		for (let t = 0; t < 4; t++) if (e.charCodeAt(t) != this.readInt8(this.position() + 4 + t)) return !1;
		return !0;
	}
	createScalarList(e, t) {
		let n = [];
		for (let r = 0; r < t; ++r) {
			let t = e(r);
			t !== null && n.push(t);
		}
		return n;
	}
	createObjList(e, t) {
		let n = [];
		for (let r = 0; r < t; ++r) {
			let t = e(r);
			t !== null && n.push(t.unpack());
		}
		return n;
	}
}, wr = class e {
	constructor(e) {
		this.minalign = 1, this.vtable = null, this.vtable_in_use = 0, this.isNested = !1, this.object_start = 0, this.vtables = [], this.vector_num_elems = 0, this.force_defaults = !1, this.string_maps = null, this.text_encoder = new TextEncoder();
		let t;
		t = e || 1024, this.bb = Cr.allocate(t), this.space = t;
	}
	clear() {
		this.bb.clear(), this.space = this.bb.capacity(), this.minalign = 1, this.vtable = null, this.vtable_in_use = 0, this.isNested = !1, this.object_start = 0, this.vtables = [], this.vector_num_elems = 0, this.force_defaults = !1, this.string_maps = null;
	}
	forceDefaults(e) {
		this.force_defaults = e;
	}
	dataBuffer() {
		return this.bb;
	}
	asUint8Array() {
		return this.bb.bytes().subarray(this.bb.position(), this.bb.position() + this.offset());
	}
	prep(t, n) {
		t > this.minalign && (this.minalign = t);
		let r = ~(this.bb.capacity() - this.space + n) + 1 & t - 1;
		for (; this.space < r + t + n;) {
			let t = this.bb.capacity();
			this.bb = e.growByteBuffer(this.bb), this.space += this.bb.capacity() - t;
		}
		this.pad(r);
	}
	pad(e) {
		for (let t = 0; t < e; t++) this.bb.writeInt8(--this.space, 0);
	}
	writeInt8(e) {
		this.bb.writeInt8(--this.space, e);
	}
	writeInt16(e) {
		this.bb.writeInt16(this.space -= 2, e);
	}
	writeInt32(e) {
		this.bb.writeInt32(this.space -= 4, e);
	}
	writeInt64(e) {
		this.bb.writeInt64(this.space -= 8, e);
	}
	writeFloat32(e) {
		this.bb.writeFloat32(this.space -= 4, e);
	}
	writeFloat64(e) {
		this.bb.writeFloat64(this.space -= 8, e);
	}
	addInt8(e) {
		this.prep(1, 0), this.writeInt8(e);
	}
	addInt16(e) {
		this.prep(2, 0), this.writeInt16(e);
	}
	addInt32(e) {
		this.prep(4, 0), this.writeInt32(e);
	}
	addInt64(e) {
		this.prep(8, 0), this.writeInt64(e);
	}
	addFloat32(e) {
		this.prep(4, 0), this.writeFloat32(e);
	}
	addFloat64(e) {
		this.prep(8, 0), this.writeFloat64(e);
	}
	addFieldInt8(e, t, n) {
		(this.force_defaults || t != n) && (this.addInt8(t), this.slot(e));
	}
	addFieldInt16(e, t, n) {
		(this.force_defaults || t != n) && (this.addInt16(t), this.slot(e));
	}
	addFieldInt32(e, t, n) {
		(this.force_defaults || t != n) && (this.addInt32(t), this.slot(e));
	}
	addFieldInt64(e, t, n) {
		(this.force_defaults || t !== n) && (this.addInt64(t), this.slot(e));
	}
	addFieldFloat32(e, t, n) {
		(this.force_defaults || t != n) && (this.addFloat32(t), this.slot(e));
	}
	addFieldFloat64(e, t, n) {
		(this.force_defaults || t != n) && (this.addFloat64(t), this.slot(e));
	}
	addFieldOffset(e, t, n) {
		(this.force_defaults || t != n) && (this.addOffset(t), this.slot(e));
	}
	addFieldStruct(e, t, n) {
		t != n && (this.nested(t), this.slot(e));
	}
	nested(e) {
		if (e != this.offset()) throw TypeError("FlatBuffers: struct must be serialized inline.");
	}
	notNested() {
		if (this.isNested) throw TypeError("FlatBuffers: object serialization must not be nested.");
	}
	slot(e) {
		this.vtable !== null && (this.vtable[e] = this.offset());
	}
	offset() {
		return this.bb.capacity() - this.space;
	}
	static growByteBuffer(e) {
		let t = e.capacity();
		if (t & 0xc0000000) throw Error("FlatBuffers: cannot grow buffer beyond 2 gigabytes.");
		let n = t << 1, r = Cr.allocate(n);
		return r.setPosition(n - t), r.bytes().set(e.bytes(), n - t), r;
	}
	addOffset(e) {
		this.prep(4, 0), this.writeInt32(this.offset() - e + 4);
	}
	startObject(e) {
		this.notNested(), this.vtable ??= [], this.vtable_in_use = e;
		for (let t = 0; t < e; t++) this.vtable[t] = 0;
		this.isNested = !0, this.object_start = this.offset();
	}
	endObject() {
		if (this.vtable == null || !this.isNested) throw Error("FlatBuffers: endObject called without startObject");
		this.addInt32(0);
		let e = this.offset(), t = this.vtable_in_use - 1;
		for (; t >= 0 && this.vtable[t] == 0; t--);
		let n = t + 1;
		for (; t >= 0; t--) this.addInt16(this.vtable[t] == 0 ? 0 : e - this.vtable[t]);
		this.addInt16(e - this.object_start);
		let r = (n + 2) * 2;
		this.addInt16(r);
		let i = 0, a = this.space;
		e: for (t = 0; t < this.vtables.length; t++) {
			let e = this.bb.capacity() - this.vtables[t];
			if (r == this.bb.readInt16(e)) {
				for (let t = 2; t < r; t += 2) if (this.bb.readInt16(a + t) != this.bb.readInt16(e + t)) continue e;
				i = this.vtables[t];
				break;
			}
		}
		return i ? (this.space = this.bb.capacity() - e, this.bb.writeInt32(this.space, i - e)) : (this.vtables.push(this.offset()), this.bb.writeInt32(this.bb.capacity() - e, this.offset() - e)), this.isNested = !1, e;
	}
	finish(e, t, n) {
		let r = n ? 4 : 0;
		if (t) {
			let e = t;
			if (this.prep(this.minalign, 8 + r), e.length != 4) throw TypeError("FlatBuffers: file identifier must be length 4");
			for (let t = 3; t >= 0; t--) this.writeInt8(e.charCodeAt(t));
		}
		this.prep(this.minalign, 4 + r), this.addOffset(e), r && this.addInt32(this.bb.capacity() - this.space), this.bb.setPosition(this.space);
	}
	finishSizePrefixed(e, t) {
		this.finish(e, t, !0);
	}
	requiredField(e, t) {
		let n = this.bb.capacity() - e, r = n - this.bb.readInt32(n);
		if (!(t < this.bb.readInt16(r) && this.bb.readInt16(r + t) != 0)) throw TypeError("FlatBuffers: field " + t + " must be set");
	}
	startVector(e, t, n) {
		this.notNested(), this.vector_num_elems = t, this.prep(4, e * t), this.prep(n, e * t);
	}
	endVector() {
		return this.writeInt32(this.vector_num_elems), this.offset();
	}
	createSharedString(e) {
		if (!e) return 0;
		if (this.string_maps ||= /* @__PURE__ */ new Map(), this.string_maps.has(e)) return this.string_maps.get(e);
		let t = this.createString(e);
		return this.string_maps.set(e, t), t;
	}
	createString(e) {
		if (e == null) return 0;
		let t;
		return t = e instanceof Uint8Array ? e : this.text_encoder.encode(e), this.addInt8(0), this.startVector(1, t.length, 1), this.bb.setPosition(this.space -= t.length), this.bb.bytes().set(t, this.space), this.endVector();
	}
	createByteVector(e) {
		return e == null ? 0 : (this.startVector(1, e.length, 1), this.bb.setPosition(this.space -= e.length), this.bb.bytes().set(e, this.space), this.endVector());
	}
	createObjectOffset(e) {
		return e === null ? 0 : typeof e == "string" ? this.createString(e) : e.pack(this);
	}
	createObjectOffsetList(e) {
		let t = [];
		for (let n = 0; n < e.length; ++n) {
			let r = e[n];
			if (r !== null) t.push(this.createObjectOffset(r));
			else throw TypeError("FlatBuffers: Argument for createObjectOffsetList cannot contain null.");
		}
		return t;
	}
	createStructOffsetList(e, t) {
		return t(this, e.length), this.createObjectOffsetList(e.slice().reverse()), this.endVector();
	}
}, Tr;
{
	let e = Tr ||= {};
	e[e.BUFFER = 0] = "BUFFER";
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/fb/compression-type.mjs
var Er;
{
	let e = Er ||= {};
	e[e.LZ4_FRAME = 0] = "LZ4_FRAME", e[e.ZSTD = 1] = "ZSTD";
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/fb/body-compression.mjs
var ei = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsBodyCompression(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsBodyCompression(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	codec() {
		let e = this.bb.__offset(this.bb_pos, 4);
		return e ? this.bb.readInt8(this.bb_pos + e) : Er.LZ4_FRAME;
	}
	method() {
		let e = this.bb.__offset(this.bb_pos, 6);
		return e ? this.bb.readInt8(this.bb_pos + e) : Tr.BUFFER;
	}
	static startBodyCompression(e) {
		e.startObject(2);
	}
	static addCodec(e, t) {
		e.addFieldInt8(0, t, Er.LZ4_FRAME);
	}
	static addMethod(e, t) {
		e.addFieldInt8(1, t, Tr.BUFFER);
	}
	static endBodyCompression(e) {
		return e.endObject();
	}
	static createBodyCompression(t, n, r) {
		return e.startBodyCompression(t), e.addCodec(t, n), e.addMethod(t, r), e.endBodyCompression(t);
	}
}, ti = class {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	offset() {
		return this.bb.readInt64(this.bb_pos);
	}
	length() {
		return this.bb.readInt64(this.bb_pos + 8);
	}
	static sizeOf() {
		return 16;
	}
	static createBuffer(e, t, n) {
		return e.prep(8, 16), e.writeInt64(BigInt(n ?? 0)), e.writeInt64(BigInt(t ?? 0)), e.offset();
	}
}, ni = class {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	length() {
		return this.bb.readInt64(this.bb_pos);
	}
	nullCount() {
		return this.bb.readInt64(this.bb_pos + 8);
	}
	static sizeOf() {
		return 16;
	}
	static createFieldNode(e, t, n) {
		return e.prep(8, 16), e.writeInt64(BigInt(n ?? 0)), e.writeInt64(BigInt(t ?? 0)), e.offset();
	}
}, ri = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsRecordBatch(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsRecordBatch(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	length() {
		let e = this.bb.__offset(this.bb_pos, 4);
		return e ? this.bb.readInt64(this.bb_pos + e) : BigInt("0");
	}
	nodes(e, t) {
		let n = this.bb.__offset(this.bb_pos, 6);
		return n ? (t || new ni()).__init(this.bb.__vector(this.bb_pos + n) + e * 16, this.bb) : null;
	}
	nodesLength() {
		let e = this.bb.__offset(this.bb_pos, 6);
		return e ? this.bb.__vector_len(this.bb_pos + e) : 0;
	}
	buffers(e, t) {
		let n = this.bb.__offset(this.bb_pos, 8);
		return n ? (t || new ti()).__init(this.bb.__vector(this.bb_pos + n) + e * 16, this.bb) : null;
	}
	buffersLength() {
		let e = this.bb.__offset(this.bb_pos, 8);
		return e ? this.bb.__vector_len(this.bb_pos + e) : 0;
	}
	compression(e) {
		let t = this.bb.__offset(this.bb_pos, 10);
		return t ? (e || new ei()).__init(this.bb.__indirect(this.bb_pos + t), this.bb) : null;
	}
	static startRecordBatch(e) {
		e.startObject(4);
	}
	static addLength(e, t) {
		e.addFieldInt64(0, t, BigInt("0"));
	}
	static addNodes(e, t) {
		e.addFieldOffset(1, t, 0);
	}
	static startNodesVector(e, t) {
		e.startVector(16, t, 8);
	}
	static addBuffers(e, t) {
		e.addFieldOffset(2, t, 0);
	}
	static startBuffersVector(e, t) {
		e.startVector(16, t, 8);
	}
	static addCompression(e, t) {
		e.addFieldOffset(3, t, 0);
	}
	static endRecordBatch(e) {
		return e.endObject();
	}
}, ii = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsDictionaryBatch(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsDictionaryBatch(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	id() {
		let e = this.bb.__offset(this.bb_pos, 4);
		return e ? this.bb.readInt64(this.bb_pos + e) : BigInt("0");
	}
	data(e) {
		let t = this.bb.__offset(this.bb_pos, 6);
		return t ? (e || new ri()).__init(this.bb.__indirect(this.bb_pos + t), this.bb) : null;
	}
	isDelta() {
		let e = this.bb.__offset(this.bb_pos, 8);
		return e ? !!this.bb.readInt8(this.bb_pos + e) : !1;
	}
	static startDictionaryBatch(e) {
		e.startObject(3);
	}
	static addId(e, t) {
		e.addFieldInt64(0, t, BigInt("0"));
	}
	static addData(e, t) {
		e.addFieldOffset(1, t, 0);
	}
	static addIsDelta(e, t) {
		e.addFieldInt8(2, +t, 0);
	}
	static endDictionaryBatch(e) {
		return e.endObject();
	}
}, ai;
{
	let e = ai ||= {};
	e[e.Little = 0] = "Little", e[e.Big = 1] = "Big";
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/fb/dictionary-kind.mjs
var oi;
{
	let e = oi ||= {};
	e[e.DenseArray = 0] = "DenseArray";
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/fb/int.mjs
var si = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsInt(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsInt(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	bitWidth() {
		let e = this.bb.__offset(this.bb_pos, 4);
		return e ? this.bb.readInt32(this.bb_pos + e) : 0;
	}
	isSigned() {
		let e = this.bb.__offset(this.bb_pos, 6);
		return e ? !!this.bb.readInt8(this.bb_pos + e) : !1;
	}
	static startInt(e) {
		e.startObject(2);
	}
	static addBitWidth(e, t) {
		e.addFieldInt32(0, t, 0);
	}
	static addIsSigned(e, t) {
		e.addFieldInt8(1, +t, 0);
	}
	static endInt(e) {
		return e.endObject();
	}
	static createInt(t, n, r) {
		return e.startInt(t), e.addBitWidth(t, n), e.addIsSigned(t, r), e.endInt(t);
	}
}, ci = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsDictionaryEncoding(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsDictionaryEncoding(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	id() {
		let e = this.bb.__offset(this.bb_pos, 4);
		return e ? this.bb.readInt64(this.bb_pos + e) : BigInt("0");
	}
	indexType(e) {
		let t = this.bb.__offset(this.bb_pos, 6);
		return t ? (e || new si()).__init(this.bb.__indirect(this.bb_pos + t), this.bb) : null;
	}
	isOrdered() {
		let e = this.bb.__offset(this.bb_pos, 8);
		return e ? !!this.bb.readInt8(this.bb_pos + e) : !1;
	}
	dictionaryKind() {
		let e = this.bb.__offset(this.bb_pos, 10);
		return e ? this.bb.readInt16(this.bb_pos + e) : oi.DenseArray;
	}
	static startDictionaryEncoding(e) {
		e.startObject(4);
	}
	static addId(e, t) {
		e.addFieldInt64(0, t, BigInt("0"));
	}
	static addIndexType(e, t) {
		e.addFieldOffset(1, t, 0);
	}
	static addIsOrdered(e, t) {
		e.addFieldInt8(2, +t, 0);
	}
	static addDictionaryKind(e, t) {
		e.addFieldInt16(3, t, oi.DenseArray);
	}
	static endDictionaryEncoding(e) {
		return e.endObject();
	}
}, li = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsKeyValue(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsKeyValue(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	key(e) {
		let t = this.bb.__offset(this.bb_pos, 4);
		return t ? this.bb.__string(this.bb_pos + t, e) : null;
	}
	value(e) {
		let t = this.bb.__offset(this.bb_pos, 6);
		return t ? this.bb.__string(this.bb_pos + t, e) : null;
	}
	static startKeyValue(e) {
		e.startObject(2);
	}
	static addKey(e, t) {
		e.addFieldOffset(0, t, 0);
	}
	static addValue(e, t) {
		e.addFieldOffset(1, t, 0);
	}
	static endKeyValue(e) {
		return e.endObject();
	}
	static createKeyValue(t, n, r) {
		return e.startKeyValue(t), e.addKey(t, n), e.addValue(t, r), e.endKeyValue(t);
	}
}, ui = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsBinary(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsBinary(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static startBinary(e) {
		e.startObject(0);
	}
	static endBinary(e) {
		return e.endObject();
	}
	static createBinary(t) {
		return e.startBinary(t), e.endBinary(t);
	}
}, di = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsBool(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsBool(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static startBool(e) {
		e.startObject(0);
	}
	static endBool(e) {
		return e.endObject();
	}
	static createBool(t) {
		return e.startBool(t), e.endBool(t);
	}
}, fi = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsDate(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsDate(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	unit() {
		let e = this.bb.__offset(this.bb_pos, 4);
		return e ? this.bb.readInt16(this.bb_pos + e) : gr.MILLISECOND;
	}
	static startDate(e) {
		e.startObject(1);
	}
	static addUnit(e, t) {
		e.addFieldInt16(0, t, gr.MILLISECOND);
	}
	static endDate(e) {
		return e.endObject();
	}
	static createDate(t, n) {
		return e.startDate(t), e.addUnit(t, n), e.endDate(t);
	}
}, pi = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsDecimal(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsDecimal(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	precision() {
		let e = this.bb.__offset(this.bb_pos, 4);
		return e ? this.bb.readInt32(this.bb_pos + e) : 0;
	}
	scale() {
		let e = this.bb.__offset(this.bb_pos, 6);
		return e ? this.bb.readInt32(this.bb_pos + e) : 0;
	}
	bitWidth() {
		let e = this.bb.__offset(this.bb_pos, 8);
		return e ? this.bb.readInt32(this.bb_pos + e) : 128;
	}
	static startDecimal(e) {
		e.startObject(3);
	}
	static addPrecision(e, t) {
		e.addFieldInt32(0, t, 0);
	}
	static addScale(e, t) {
		e.addFieldInt32(1, t, 0);
	}
	static addBitWidth(e, t) {
		e.addFieldInt32(2, t, 128);
	}
	static endDecimal(e) {
		return e.endObject();
	}
	static createDecimal(t, n, r, i) {
		return e.startDecimal(t), e.addPrecision(t, n), e.addScale(t, r), e.addBitWidth(t, i), e.endDecimal(t);
	}
}, mi = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsDuration(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsDuration(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	unit() {
		let e = this.bb.__offset(this.bb_pos, 4);
		return e ? this.bb.readInt16(this.bb_pos + e) : E.MILLISECOND;
	}
	static startDuration(e) {
		e.startObject(1);
	}
	static addUnit(e, t) {
		e.addFieldInt16(0, t, E.MILLISECOND);
	}
	static endDuration(e) {
		return e.endObject();
	}
	static createDuration(t, n) {
		return e.startDuration(t), e.addUnit(t, n), e.endDuration(t);
	}
}, hi = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsFixedSizeBinary(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsFixedSizeBinary(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	byteWidth() {
		let e = this.bb.__offset(this.bb_pos, 4);
		return e ? this.bb.readInt32(this.bb_pos + e) : 0;
	}
	static startFixedSizeBinary(e) {
		e.startObject(1);
	}
	static addByteWidth(e, t) {
		e.addFieldInt32(0, t, 0);
	}
	static endFixedSizeBinary(e) {
		return e.endObject();
	}
	static createFixedSizeBinary(t, n) {
		return e.startFixedSizeBinary(t), e.addByteWidth(t, n), e.endFixedSizeBinary(t);
	}
}, gi = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsFixedSizeList(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsFixedSizeList(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	listSize() {
		let e = this.bb.__offset(this.bb_pos, 4);
		return e ? this.bb.readInt32(this.bb_pos + e) : 0;
	}
	static startFixedSizeList(e) {
		e.startObject(1);
	}
	static addListSize(e, t) {
		e.addFieldInt32(0, t, 0);
	}
	static endFixedSizeList(e) {
		return e.endObject();
	}
	static createFixedSizeList(t, n) {
		return e.startFixedSizeList(t), e.addListSize(t, n), e.endFixedSizeList(t);
	}
}, _i = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsFloatingPoint(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsFloatingPoint(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	precision() {
		let e = this.bb.__offset(this.bb_pos, 4);
		return e ? this.bb.readInt16(this.bb_pos + e) : T.HALF;
	}
	static startFloatingPoint(e) {
		e.startObject(1);
	}
	static addPrecision(e, t) {
		e.addFieldInt16(0, t, T.HALF);
	}
	static endFloatingPoint(e) {
		return e.endObject();
	}
	static createFloatingPoint(t, n) {
		return e.startFloatingPoint(t), e.addPrecision(t, n), e.endFloatingPoint(t);
	}
}, vi = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsInterval(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsInterval(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	unit() {
		let e = this.bb.__offset(this.bb_pos, 4);
		return e ? this.bb.readInt16(this.bb_pos + e) : _r.YEAR_MONTH;
	}
	static startInterval(e) {
		e.startObject(1);
	}
	static addUnit(e, t) {
		e.addFieldInt16(0, t, _r.YEAR_MONTH);
	}
	static endInterval(e) {
		return e.endObject();
	}
	static createInterval(t, n) {
		return e.startInterval(t), e.addUnit(t, n), e.endInterval(t);
	}
}, yi = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsLargeBinary(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsLargeBinary(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static startLargeBinary(e) {
		e.startObject(0);
	}
	static endLargeBinary(e) {
		return e.endObject();
	}
	static createLargeBinary(t) {
		return e.startLargeBinary(t), e.endLargeBinary(t);
	}
}, bi = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsLargeUtf8(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsLargeUtf8(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static startLargeUtf8(e) {
		e.startObject(0);
	}
	static endLargeUtf8(e) {
		return e.endObject();
	}
	static createLargeUtf8(t) {
		return e.startLargeUtf8(t), e.endLargeUtf8(t);
	}
}, xi = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsList(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsList(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static startList(e) {
		e.startObject(0);
	}
	static endList(e) {
		return e.endObject();
	}
	static createList(t) {
		return e.startList(t), e.endList(t);
	}
}, Si = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsMap(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsMap(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	keysSorted() {
		let e = this.bb.__offset(this.bb_pos, 4);
		return e ? !!this.bb.readInt8(this.bb_pos + e) : !1;
	}
	static startMap(e) {
		e.startObject(1);
	}
	static addKeysSorted(e, t) {
		e.addFieldInt8(0, +t, 0);
	}
	static endMap(e) {
		return e.endObject();
	}
	static createMap(t, n) {
		return e.startMap(t), e.addKeysSorted(t, n), e.endMap(t);
	}
}, Ci = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsNull(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsNull(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static startNull(e) {
		e.startObject(0);
	}
	static endNull(e) {
		return e.endObject();
	}
	static createNull(t) {
		return e.startNull(t), e.endNull(t);
	}
}, wi = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsStruct_(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsStruct_(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static startStruct_(e) {
		e.startObject(0);
	}
	static endStruct_(e) {
		return e.endObject();
	}
	static createStruct_(t) {
		return e.startStruct_(t), e.endStruct_(t);
	}
}, Ti = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsTime(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsTime(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	unit() {
		let e = this.bb.__offset(this.bb_pos, 4);
		return e ? this.bb.readInt16(this.bb_pos + e) : E.MILLISECOND;
	}
	bitWidth() {
		let e = this.bb.__offset(this.bb_pos, 6);
		return e ? this.bb.readInt32(this.bb_pos + e) : 32;
	}
	static startTime(e) {
		e.startObject(2);
	}
	static addUnit(e, t) {
		e.addFieldInt16(0, t, E.MILLISECOND);
	}
	static addBitWidth(e, t) {
		e.addFieldInt32(1, t, 32);
	}
	static endTime(e) {
		return e.endObject();
	}
	static createTime(t, n, r) {
		return e.startTime(t), e.addUnit(t, n), e.addBitWidth(t, r), e.endTime(t);
	}
}, Ei = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsTimestamp(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsTimestamp(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	unit() {
		let e = this.bb.__offset(this.bb_pos, 4);
		return e ? this.bb.readInt16(this.bb_pos + e) : E.SECOND;
	}
	timezone(e) {
		let t = this.bb.__offset(this.bb_pos, 6);
		return t ? this.bb.__string(this.bb_pos + t, e) : null;
	}
	static startTimestamp(e) {
		e.startObject(2);
	}
	static addUnit(e, t) {
		e.addFieldInt16(0, t, E.SECOND);
	}
	static addTimezone(e, t) {
		e.addFieldOffset(1, t, 0);
	}
	static endTimestamp(e) {
		return e.endObject();
	}
	static createTimestamp(t, n, r) {
		return e.startTimestamp(t), e.addUnit(t, n), e.addTimezone(t, r), e.endTimestamp(t);
	}
}, ea = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsUnion(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsUnion(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	mode() {
		let e = this.bb.__offset(this.bb_pos, 4);
		return e ? this.bb.readInt16(this.bb_pos + e) : w.Sparse;
	}
	typeIds(e) {
		let t = this.bb.__offset(this.bb_pos, 6);
		return t ? this.bb.readInt32(this.bb.__vector(this.bb_pos + t) + e * 4) : 0;
	}
	typeIdsLength() {
		let e = this.bb.__offset(this.bb_pos, 6);
		return e ? this.bb.__vector_len(this.bb_pos + e) : 0;
	}
	typeIdsArray() {
		let e = this.bb.__offset(this.bb_pos, 6);
		return e ? new Int32Array(this.bb.bytes().buffer, this.bb.bytes().byteOffset + this.bb.__vector(this.bb_pos + e), this.bb.__vector_len(this.bb_pos + e)) : null;
	}
	static startUnion(e) {
		e.startObject(2);
	}
	static addMode(e, t) {
		e.addFieldInt16(0, t, w.Sparse);
	}
	static addTypeIds(e, t) {
		e.addFieldOffset(1, t, 0);
	}
	static createTypeIdsVector(e, t) {
		e.startVector(4, t.length, 4);
		for (let n = t.length - 1; n >= 0; n--) e.addInt32(t[n]);
		return e.endVector();
	}
	static startTypeIdsVector(e, t) {
		e.startVector(4, t, 4);
	}
	static endUnion(e) {
		return e.endObject();
	}
	static createUnion(t, n, r) {
		return e.startUnion(t), e.addMode(t, n), e.addTypeIds(t, r), e.endUnion(t);
	}
}, ta = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsUtf8(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsUtf8(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static startUtf8(e) {
		e.startObject(0);
	}
	static endUtf8(e) {
		return e.endObject();
	}
	static createUtf8(t) {
		return e.startUtf8(t), e.endUtf8(t);
	}
}, D;
{
	let e = D ||= {};
	e[e.NONE = 0] = "NONE", e[e.Null = 1] = "Null", e[e.Int = 2] = "Int", e[e.FloatingPoint = 3] = "FloatingPoint", e[e.Binary = 4] = "Binary", e[e.Utf8 = 5] = "Utf8", e[e.Bool = 6] = "Bool", e[e.Decimal = 7] = "Decimal", e[e.Date = 8] = "Date", e[e.Time = 9] = "Time", e[e.Timestamp = 10] = "Timestamp", e[e.Interval = 11] = "Interval", e[e.List = 12] = "List", e[e.Struct_ = 13] = "Struct_", e[e.Union = 14] = "Union", e[e.FixedSizeBinary = 15] = "FixedSizeBinary", e[e.FixedSizeList = 16] = "FixedSizeList", e[e.Map = 17] = "Map", e[e.Duration = 18] = "Duration", e[e.LargeBinary = 19] = "LargeBinary", e[e.LargeUtf8 = 20] = "LargeUtf8", e[e.LargeList = 21] = "LargeList", e[e.RunEndEncoded = 22] = "RunEndEncoded";
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/fb/field.mjs
var na = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsField(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsField(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	name(e) {
		let t = this.bb.__offset(this.bb_pos, 4);
		return t ? this.bb.__string(this.bb_pos + t, e) : null;
	}
	nullable() {
		let e = this.bb.__offset(this.bb_pos, 6);
		return e ? !!this.bb.readInt8(this.bb_pos + e) : !1;
	}
	typeType() {
		let e = this.bb.__offset(this.bb_pos, 8);
		return e ? this.bb.readUint8(this.bb_pos + e) : D.NONE;
	}
	type(e) {
		let t = this.bb.__offset(this.bb_pos, 10);
		return t ? this.bb.__union(e, this.bb_pos + t) : null;
	}
	dictionary(e) {
		let t = this.bb.__offset(this.bb_pos, 12);
		return t ? (e || new ci()).__init(this.bb.__indirect(this.bb_pos + t), this.bb) : null;
	}
	children(t, n) {
		let r = this.bb.__offset(this.bb_pos, 14);
		return r ? (n || new e()).__init(this.bb.__indirect(this.bb.__vector(this.bb_pos + r) + t * 4), this.bb) : null;
	}
	childrenLength() {
		let e = this.bb.__offset(this.bb_pos, 14);
		return e ? this.bb.__vector_len(this.bb_pos + e) : 0;
	}
	customMetadata(e, t) {
		let n = this.bb.__offset(this.bb_pos, 16);
		return n ? (t || new li()).__init(this.bb.__indirect(this.bb.__vector(this.bb_pos + n) + e * 4), this.bb) : null;
	}
	customMetadataLength() {
		let e = this.bb.__offset(this.bb_pos, 16);
		return e ? this.bb.__vector_len(this.bb_pos + e) : 0;
	}
	static startField(e) {
		e.startObject(7);
	}
	static addName(e, t) {
		e.addFieldOffset(0, t, 0);
	}
	static addNullable(e, t) {
		e.addFieldInt8(1, +t, 0);
	}
	static addTypeType(e, t) {
		e.addFieldInt8(2, t, D.NONE);
	}
	static addType(e, t) {
		e.addFieldOffset(3, t, 0);
	}
	static addDictionary(e, t) {
		e.addFieldOffset(4, t, 0);
	}
	static addChildren(e, t) {
		e.addFieldOffset(5, t, 0);
	}
	static createChildrenVector(e, t) {
		e.startVector(4, t.length, 4);
		for (let n = t.length - 1; n >= 0; n--) e.addOffset(t[n]);
		return e.endVector();
	}
	static startChildrenVector(e, t) {
		e.startVector(4, t, 4);
	}
	static addCustomMetadata(e, t) {
		e.addFieldOffset(6, t, 0);
	}
	static createCustomMetadataVector(e, t) {
		e.startVector(4, t.length, 4);
		for (let n = t.length - 1; n >= 0; n--) e.addOffset(t[n]);
		return e.endVector();
	}
	static startCustomMetadataVector(e, t) {
		e.startVector(4, t, 4);
	}
	static endField(e) {
		return e.endObject();
	}
}, ra = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsSchema(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsSchema(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	endianness() {
		let e = this.bb.__offset(this.bb_pos, 4);
		return e ? this.bb.readInt16(this.bb_pos + e) : ai.Little;
	}
	fields(e, t) {
		let n = this.bb.__offset(this.bb_pos, 6);
		return n ? (t || new na()).__init(this.bb.__indirect(this.bb.__vector(this.bb_pos + n) + e * 4), this.bb) : null;
	}
	fieldsLength() {
		let e = this.bb.__offset(this.bb_pos, 6);
		return e ? this.bb.__vector_len(this.bb_pos + e) : 0;
	}
	customMetadata(e, t) {
		let n = this.bb.__offset(this.bb_pos, 8);
		return n ? (t || new li()).__init(this.bb.__indirect(this.bb.__vector(this.bb_pos + n) + e * 4), this.bb) : null;
	}
	customMetadataLength() {
		let e = this.bb.__offset(this.bb_pos, 8);
		return e ? this.bb.__vector_len(this.bb_pos + e) : 0;
	}
	features(e) {
		let t = this.bb.__offset(this.bb_pos, 10);
		return t ? this.bb.readInt64(this.bb.__vector(this.bb_pos + t) + e * 8) : BigInt(0);
	}
	featuresLength() {
		let e = this.bb.__offset(this.bb_pos, 10);
		return e ? this.bb.__vector_len(this.bb_pos + e) : 0;
	}
	static startSchema(e) {
		e.startObject(4);
	}
	static addEndianness(e, t) {
		e.addFieldInt16(0, t, ai.Little);
	}
	static addFields(e, t) {
		e.addFieldOffset(1, t, 0);
	}
	static createFieldsVector(e, t) {
		e.startVector(4, t.length, 4);
		for (let n = t.length - 1; n >= 0; n--) e.addOffset(t[n]);
		return e.endVector();
	}
	static startFieldsVector(e, t) {
		e.startVector(4, t, 4);
	}
	static addCustomMetadata(e, t) {
		e.addFieldOffset(2, t, 0);
	}
	static createCustomMetadataVector(e, t) {
		e.startVector(4, t.length, 4);
		for (let n = t.length - 1; n >= 0; n--) e.addOffset(t[n]);
		return e.endVector();
	}
	static startCustomMetadataVector(e, t) {
		e.startVector(4, t, 4);
	}
	static addFeatures(e, t) {
		e.addFieldOffset(3, t, 0);
	}
	static createFeaturesVector(e, t) {
		e.startVector(8, t.length, 8);
		for (let n = t.length - 1; n >= 0; n--) e.addInt64(t[n]);
		return e.endVector();
	}
	static startFeaturesVector(e, t) {
		e.startVector(8, t, 8);
	}
	static endSchema(e) {
		return e.endObject();
	}
	static finishSchemaBuffer(e, t) {
		e.finish(t);
	}
	static finishSizePrefixedSchemaBuffer(e, t) {
		e.finish(t, void 0, !0);
	}
	static createSchema(t, n, r, i, a) {
		return e.startSchema(t), e.addEndianness(t, n), e.addFields(t, r), e.addCustomMetadata(t, i), e.addFeatures(t, a), e.endSchema(t);
	}
}, O;
{
	let e = O ||= {};
	e[e.NONE = 0] = "NONE", e[e.Schema = 1] = "Schema", e[e.DictionaryBatch = 2] = "DictionaryBatch", e[e.RecordBatch = 3] = "RecordBatch", e[e.Tensor = 4] = "Tensor", e[e.SparseTensor = 5] = "SparseTensor";
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/enum.mjs
var k;
{
	let e = k ||= {};
	e[e.NONE = 0] = "NONE", e[e.Null = 1] = "Null", e[e.Int = 2] = "Int", e[e.Float = 3] = "Float", e[e.Binary = 4] = "Binary", e[e.Utf8 = 5] = "Utf8", e[e.Bool = 6] = "Bool", e[e.Decimal = 7] = "Decimal", e[e.Date = 8] = "Date", e[e.Time = 9] = "Time", e[e.Timestamp = 10] = "Timestamp", e[e.Interval = 11] = "Interval", e[e.List = 12] = "List", e[e.Struct = 13] = "Struct", e[e.Union = 14] = "Union", e[e.FixedSizeBinary = 15] = "FixedSizeBinary", e[e.FixedSizeList = 16] = "FixedSizeList", e[e.Map = 17] = "Map", e[e.Duration = 18] = "Duration", e[e.LargeBinary = 19] = "LargeBinary", e[e.LargeUtf8 = 20] = "LargeUtf8", e[e.Dictionary = -1] = "Dictionary", e[e.Int8 = -2] = "Int8", e[e.Int16 = -3] = "Int16", e[e.Int32 = -4] = "Int32", e[e.Int64 = -5] = "Int64", e[e.Uint8 = -6] = "Uint8", e[e.Uint16 = -7] = "Uint16", e[e.Uint32 = -8] = "Uint32", e[e.Uint64 = -9] = "Uint64", e[e.Float16 = -10] = "Float16", e[e.Float32 = -11] = "Float32", e[e.Float64 = -12] = "Float64", e[e.DateDay = -13] = "DateDay", e[e.DateMillisecond = -14] = "DateMillisecond", e[e.TimestampSecond = -15] = "TimestampSecond", e[e.TimestampMillisecond = -16] = "TimestampMillisecond", e[e.TimestampMicrosecond = -17] = "TimestampMicrosecond", e[e.TimestampNanosecond = -18] = "TimestampNanosecond", e[e.TimeSecond = -19] = "TimeSecond", e[e.TimeMillisecond = -20] = "TimeMillisecond", e[e.TimeMicrosecond = -21] = "TimeMicrosecond", e[e.TimeNanosecond = -22] = "TimeNanosecond", e[e.DenseUnion = -23] = "DenseUnion", e[e.SparseUnion = -24] = "SparseUnion", e[e.IntervalDayTime = -25] = "IntervalDayTime", e[e.IntervalYearMonth = -26] = "IntervalYearMonth", e[e.DurationSecond = -27] = "DurationSecond", e[e.DurationMillisecond = -28] = "DurationMillisecond", e[e.DurationMicrosecond = -29] = "DurationMicrosecond", e[e.DurationNanosecond = -30] = "DurationNanosecond";
}
var ia;
{
	let e = ia ||= {};
	e[e.OFFSET = 0] = "OFFSET", e[e.DATA = 1] = "DATA", e[e.VALIDITY = 2] = "VALIDITY", e[e.TYPE = 3] = "TYPE";
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/util/pretty.mjs
var aa = void 0;
function oa(e) {
	if (e === null) return "null";
	if (e === aa) return "undefined";
	switch (typeof e) {
		case "number":
		case "bigint": return `${e}`;
		case "string": return `"${e}"`;
	}
	return typeof e[Symbol.toPrimitive] == "function" ? e[Symbol.toPrimitive]("string") : ArrayBuffer.isView(e) ? e instanceof BigInt64Array || e instanceof BigUint64Array ? `[${[...e].map((e) => oa(e))}]` : `[${e}]` : ArrayBuffer.isView(e) ? `[${e}]` : JSON.stringify(e, (e, t) => typeof t == "bigint" ? `${t}` : t);
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/util/bigint.mjs
function A(e) {
	if (typeof e == "bigint" && (e < -(2 ** 53 - 1) || e > 2 ** 53 - 1)) throw TypeError(`${e} is not safe to convert to a number.`);
	return Number(e);
}
function sa(e, t) {
	return A(e / t) + A(e % t) / A(t);
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/util/bn.mjs
var ca = Symbol.for("isArrowBigNum");
function la(e, ...t) {
	return t.length === 0 ? Object.setPrototypeOf(x(this.TypedArray, e), this.constructor.prototype) : Object.setPrototypeOf(new this.TypedArray(e, ...t), this.constructor.prototype);
}
la.prototype[ca] = !0, la.prototype.toJSON = function() {
	return `"${ha(this)}"`;
}, la.prototype.valueOf = function(e) {
	return ma(this, e);
}, la.prototype.toString = function() {
	return ha(this);
}, la.prototype[Symbol.toPrimitive] = function(e = "default") {
	switch (e) {
		case "number": return ma(this);
		case "string": return ha(this);
		case "default": return ga(this);
	}
	return ha(this);
};
function ua(...e) {
	return la.apply(this, e);
}
function da(...e) {
	return la.apply(this, e);
}
function fa(...e) {
	return la.apply(this, e);
}
Object.setPrototypeOf(ua.prototype, Object.create(Int32Array.prototype)), Object.setPrototypeOf(da.prototype, Object.create(Uint32Array.prototype)), Object.setPrototypeOf(fa.prototype, Object.create(Uint32Array.prototype)), Object.assign(ua.prototype, la.prototype, {
	constructor: ua,
	signed: !0,
	TypedArray: Int32Array,
	BigIntArray: BigInt64Array
}), Object.assign(da.prototype, la.prototype, {
	constructor: da,
	signed: !1,
	TypedArray: Uint32Array,
	BigIntArray: BigUint64Array
}), Object.assign(fa.prototype, la.prototype, {
	constructor: fa,
	signed: !0,
	TypedArray: Uint32Array,
	BigIntArray: BigUint64Array
});
var pa = BigInt(4294967296) * BigInt(4294967296) - BigInt(1);
function ma(e, t) {
	let { buffer: n, byteOffset: r, byteLength: i, signed: a } = e, o = new BigUint64Array(n, r, i / 8), s = a && o.at(-1) & BigInt(1) << BigInt(63), c = BigInt(0), l = 0;
	if (s) {
		for (let e of o) c |= (e ^ pa) * (BigInt(1) << BigInt(64 * l++));
		c *= BigInt(-1), c -= BigInt(1);
	} else for (let e of o) c |= e * (BigInt(1) << BigInt(64 * l++));
	if (typeof t == "number") {
		let e = BigInt(10 ** t), n = c / e, r = c % e;
		return A(n) + A(r) / A(e);
	}
	return A(c);
}
function ha(e) {
	if (e.byteLength === 8) return `${new e.BigIntArray(e.buffer, e.byteOffset, 1)[0]}`;
	if (!e.signed) return _a(e);
	let t = new Uint16Array(e.buffer, e.byteOffset, e.byteLength / 2);
	if (new Int16Array([t.at(-1)])[0] >= 0) return _a(e);
	t = t.slice();
	let n = 1;
	for (let e = 0; e < t.length; e++) {
		let r = t[e], i = ~r + n;
		t[e] = i, n &= +(r === 0);
	}
	return `-${_a(t)}`;
}
function ga(e) {
	return e.byteLength === 8 ? new e.BigIntArray(e.buffer, e.byteOffset, 1)[0] : ha(e);
}
function _a(e) {
	let t = "", n = /* @__PURE__ */ new Uint32Array(2), r = new Uint16Array(e.buffer, e.byteOffset, e.byteLength / 2), i = new Uint32Array((r = new Uint16Array(r).reverse()).buffer), a = -1, o = r.length - 1;
	do {
		for (n[0] = r[a = 0]; a < o;) r[a++] = n[1] = n[0] / 10, n[0] = (n[0] - n[1] * 10 << 16) + r[a];
		r[a] = n[1] = n[0] / 10, n[0] -= n[1] * 10, t = `${n[0]}${t}`;
	} while (i[0] || i[1] || i[2] || i[3]);
	return t ?? "0";
}
var va = class e {
	static new(e, t) {
		switch (t) {
			case !0: return new ua(e);
			case !1: return new da(e);
		}
		switch (e.constructor) {
			case Int8Array:
			case Int16Array:
			case Int32Array:
			case BigInt64Array: return new ua(e);
		}
		return e.byteLength === 16 ? new fa(e) : new da(e);
	}
	static signed(e) {
		return new ua(e);
	}
	static unsigned(e) {
		return new da(e);
	}
	static decimal(e) {
		return new fa(e);
	}
	constructor(t, n) {
		return e.new(t, n);
	}
}, ya, ba, xa, Sa, Ca, wa, Ta, Ea, eo, to, no, ro, io, ao, oo, so, co, lo, uo, fo, po, mo, j = class e {
	static isNull(e) {
		return e?.typeId === k.Null;
	}
	static isInt(e) {
		return e?.typeId === k.Int;
	}
	static isFloat(e) {
		return e?.typeId === k.Float;
	}
	static isBinary(e) {
		return e?.typeId === k.Binary;
	}
	static isLargeBinary(e) {
		return e?.typeId === k.LargeBinary;
	}
	static isUtf8(e) {
		return e?.typeId === k.Utf8;
	}
	static isLargeUtf8(e) {
		return e?.typeId === k.LargeUtf8;
	}
	static isBool(e) {
		return e?.typeId === k.Bool;
	}
	static isDecimal(e) {
		return e?.typeId === k.Decimal;
	}
	static isDate(e) {
		return e?.typeId === k.Date;
	}
	static isTime(e) {
		return e?.typeId === k.Time;
	}
	static isTimestamp(e) {
		return e?.typeId === k.Timestamp;
	}
	static isInterval(e) {
		return e?.typeId === k.Interval;
	}
	static isDuration(e) {
		return e?.typeId === k.Duration;
	}
	static isList(e) {
		return e?.typeId === k.List;
	}
	static isStruct(e) {
		return e?.typeId === k.Struct;
	}
	static isUnion(e) {
		return e?.typeId === k.Union;
	}
	static isFixedSizeBinary(e) {
		return e?.typeId === k.FixedSizeBinary;
	}
	static isFixedSizeList(e) {
		return e?.typeId === k.FixedSizeList;
	}
	static isMap(e) {
		return e?.typeId === k.Map;
	}
	static isDictionary(e) {
		return e?.typeId === k.Dictionary;
	}
	static isDenseUnion(t) {
		return e.isUnion(t) && t.mode === w.Dense;
	}
	static isSparseUnion(t) {
		return e.isUnion(t) && t.mode === w.Sparse;
	}
	constructor(e) {
		this.typeId = e;
	}
};
ya = Symbol.toStringTag, j[ya] = ((e) => (e.children = null, e.ArrayType = Array, e.OffsetArrayType = Int32Array, e[Symbol.toStringTag] = "DataType"))(j.prototype);
var ho = class extends j {
	constructor() {
		super(k.Null);
	}
	toString() {
		return "Null";
	}
};
ba = Symbol.toStringTag, ho[ba] = ((e) => e[Symbol.toStringTag] = "Null")(ho.prototype);
var go = class extends j {
	constructor(e, t) {
		super(k.Int), this.isSigned = e, this.bitWidth = t;
	}
	get ArrayType() {
		switch (this.bitWidth) {
			case 8: return this.isSigned ? Int8Array : Uint8Array;
			case 16: return this.isSigned ? Int16Array : Uint16Array;
			case 32: return this.isSigned ? Int32Array : Uint32Array;
			case 64: return this.isSigned ? BigInt64Array : BigUint64Array;
		}
		throw Error(`Unrecognized ${this[Symbol.toStringTag]} type`);
	}
	toString() {
		return `${this.isSigned ? "I" : "Ui"}nt${this.bitWidth}`;
	}
};
xa = Symbol.toStringTag, go[xa] = ((e) => (e.isSigned = null, e.bitWidth = null, e[Symbol.toStringTag] = "Int"))(go.prototype);
var _o = class extends go {
	constructor() {
		super(!0, 8);
	}
	get ArrayType() {
		return Int8Array;
	}
}, vo = class extends go {
	constructor() {
		super(!0, 16);
	}
	get ArrayType() {
		return Int16Array;
	}
}, yo = class extends go {
	constructor() {
		super(!0, 32);
	}
	get ArrayType() {
		return Int32Array;
	}
}, bo = class extends go {
	constructor() {
		super(!0, 64);
	}
	get ArrayType() {
		return BigInt64Array;
	}
}, xo = class extends go {
	constructor() {
		super(!1, 8);
	}
	get ArrayType() {
		return Uint8Array;
	}
}, So = class extends go {
	constructor() {
		super(!1, 16);
	}
	get ArrayType() {
		return Uint16Array;
	}
}, Co = class extends go {
	constructor() {
		super(!1, 32);
	}
	get ArrayType() {
		return Uint32Array;
	}
}, wo = class extends go {
	constructor() {
		super(!1, 64);
	}
	get ArrayType() {
		return BigUint64Array;
	}
};
Object.defineProperty(_o.prototype, "ArrayType", { value: Int8Array }), Object.defineProperty(vo.prototype, "ArrayType", { value: Int16Array }), Object.defineProperty(yo.prototype, "ArrayType", { value: Int32Array }), Object.defineProperty(bo.prototype, "ArrayType", { value: BigInt64Array }), Object.defineProperty(xo.prototype, "ArrayType", { value: Uint8Array }), Object.defineProperty(So.prototype, "ArrayType", { value: Uint16Array }), Object.defineProperty(Co.prototype, "ArrayType", { value: Uint32Array }), Object.defineProperty(wo.prototype, "ArrayType", { value: BigUint64Array });
var To = class extends j {
	constructor(e) {
		super(k.Float), this.precision = e;
	}
	get ArrayType() {
		switch (this.precision) {
			case T.HALF: return Uint16Array;
			case T.SINGLE: return Float32Array;
			case T.DOUBLE: return Float64Array;
		}
		throw Error(`Unrecognized ${this[Symbol.toStringTag]} type`);
	}
	toString() {
		return `Float${this.precision << 5 || 16}`;
	}
};
Sa = Symbol.toStringTag, To[Sa] = ((e) => (e.precision = null, e[Symbol.toStringTag] = "Float"))(To.prototype);
var Eo = class extends To {
	constructor() {
		super(T.HALF);
	}
}, es = class extends To {
	constructor() {
		super(T.SINGLE);
	}
}, ts = class extends To {
	constructor() {
		super(T.DOUBLE);
	}
};
Object.defineProperty(Eo.prototype, "ArrayType", { value: Uint16Array }), Object.defineProperty(es.prototype, "ArrayType", { value: Float32Array }), Object.defineProperty(ts.prototype, "ArrayType", { value: Float64Array });
var ns = class extends j {
	constructor() {
		super(k.Binary);
	}
	toString() {
		return "Binary";
	}
};
Ca = Symbol.toStringTag, ns[Ca] = ((e) => (e.ArrayType = Uint8Array, e[Symbol.toStringTag] = "Binary"))(ns.prototype);
var rs = class extends j {
	constructor() {
		super(k.LargeBinary);
	}
	toString() {
		return "LargeBinary";
	}
};
wa = Symbol.toStringTag, rs[wa] = ((e) => (e.ArrayType = Uint8Array, e.OffsetArrayType = BigInt64Array, e[Symbol.toStringTag] = "LargeBinary"))(rs.prototype);
var is = class extends j {
	constructor() {
		super(k.Utf8);
	}
	toString() {
		return "Utf8";
	}
};
Ta = Symbol.toStringTag, is[Ta] = ((e) => (e.ArrayType = Uint8Array, e[Symbol.toStringTag] = "Utf8"))(is.prototype);
var as = class extends j {
	constructor() {
		super(k.LargeUtf8);
	}
	toString() {
		return "LargeUtf8";
	}
};
Ea = Symbol.toStringTag, as[Ea] = ((e) => (e.ArrayType = Uint8Array, e.OffsetArrayType = BigInt64Array, e[Symbol.toStringTag] = "LargeUtf8"))(as.prototype);
var os = class extends j {
	constructor() {
		super(k.Bool);
	}
	toString() {
		return "Bool";
	}
};
eo = Symbol.toStringTag, os[eo] = ((e) => (e.ArrayType = Uint8Array, e[Symbol.toStringTag] = "Bool"))(os.prototype);
var ss = class extends j {
	constructor(e, t, n = 128) {
		super(k.Decimal), this.scale = e, this.precision = t, this.bitWidth = n;
	}
	toString() {
		return `Decimal[${this.precision}e${this.scale > 0 ? "+" : ""}${this.scale}]`;
	}
};
to = Symbol.toStringTag, ss[to] = ((e) => (e.scale = null, e.precision = null, e.ArrayType = Uint32Array, e[Symbol.toStringTag] = "Decimal"))(ss.prototype);
var cs = class extends j {
	constructor(e) {
		super(k.Date), this.unit = e;
	}
	toString() {
		return `Date${(this.unit + 1) * 32}<${gr[this.unit]}>`;
	}
	get ArrayType() {
		return this.unit === gr.DAY ? Int32Array : BigInt64Array;
	}
};
no = Symbol.toStringTag, cs[no] = ((e) => (e.unit = null, e[Symbol.toStringTag] = "Date"))(cs.prototype);
var ls = class extends j {
	constructor(e, t) {
		super(k.Time), this.unit = e, this.bitWidth = t;
	}
	toString() {
		return `Time${this.bitWidth}<${E[this.unit]}>`;
	}
	get ArrayType() {
		switch (this.bitWidth) {
			case 32: return Int32Array;
			case 64: return BigInt64Array;
		}
		throw Error(`Unrecognized ${this[Symbol.toStringTag]} type`);
	}
};
ro = Symbol.toStringTag, ls[ro] = ((e) => (e.unit = null, e.bitWidth = null, e[Symbol.toStringTag] = "Time"))(ls.prototype);
var us = class extends j {
	constructor(e, t) {
		super(k.Timestamp), this.unit = e, this.timezone = t;
	}
	toString() {
		return `Timestamp<${E[this.unit]}${this.timezone ? `, ${this.timezone}` : ""}>`;
	}
};
io = Symbol.toStringTag, us[io] = ((e) => (e.unit = null, e.timezone = null, e.ArrayType = BigInt64Array, e[Symbol.toStringTag] = "Timestamp"))(us.prototype);
var ds = class extends j {
	constructor(e) {
		super(k.Interval), this.unit = e;
	}
	toString() {
		return `Interval<${_r[this.unit]}>`;
	}
};
ao = Symbol.toStringTag, ds[ao] = ((e) => (e.unit = null, e.ArrayType = Int32Array, e[Symbol.toStringTag] = "Interval"))(ds.prototype);
var fs = class extends j {
	constructor(e) {
		super(k.Duration), this.unit = e;
	}
	toString() {
		return `Duration<${E[this.unit]}>`;
	}
};
oo = Symbol.toStringTag, fs[oo] = ((e) => (e.unit = null, e.ArrayType = BigInt64Array, e[Symbol.toStringTag] = "Duration"))(fs.prototype);
var ps = class extends j {
	constructor(e) {
		super(k.List), this.children = [e];
	}
	toString() {
		return `List<${this.valueType}>`;
	}
	get valueType() {
		return this.children[0].type;
	}
	get valueField() {
		return this.children[0];
	}
	get ArrayType() {
		return this.valueType.ArrayType;
	}
};
so = Symbol.toStringTag, ps[so] = ((e) => (e.children = null, e[Symbol.toStringTag] = "List"))(ps.prototype);
var ms = class extends j {
	constructor(e) {
		super(k.Struct), this.children = e;
	}
	toString() {
		return `Struct<{${this.children.map((e) => `${e.name}:${e.type}`).join(", ")}}>`;
	}
};
co = Symbol.toStringTag, ms[co] = ((e) => (e.children = null, e[Symbol.toStringTag] = "Struct"))(ms.prototype);
var hs = class extends j {
	constructor(e, t, n) {
		super(k.Union), this.mode = e, this.children = n, this.typeIds = t = Int32Array.from(t), this.typeIdToChildIndex = t.reduce((e, t, n) => (e[t] = n) && e || e, Object.create(null));
	}
	toString() {
		return `${this[Symbol.toStringTag]}<${this.children.map((e) => `${e.type}`).join(" | ")}>`;
	}
};
lo = Symbol.toStringTag, hs[lo] = ((e) => (e.mode = null, e.typeIds = null, e.children = null, e.typeIdToChildIndex = null, e.ArrayType = Int8Array, e[Symbol.toStringTag] = "Union"))(hs.prototype);
var gs = class extends j {
	constructor(e) {
		super(k.FixedSizeBinary), this.byteWidth = e;
	}
	toString() {
		return `FixedSizeBinary[${this.byteWidth}]`;
	}
};
uo = Symbol.toStringTag, gs[uo] = ((e) => (e.byteWidth = null, e.ArrayType = Uint8Array, e[Symbol.toStringTag] = "FixedSizeBinary"))(gs.prototype);
var _s = class extends j {
	constructor(e, t) {
		super(k.FixedSizeList), this.listSize = e, this.children = [t];
	}
	get valueType() {
		return this.children[0].type;
	}
	get valueField() {
		return this.children[0];
	}
	get ArrayType() {
		return this.valueType.ArrayType;
	}
	toString() {
		return `FixedSizeList[${this.listSize}]<${this.valueType}>`;
	}
};
fo = Symbol.toStringTag, _s[fo] = ((e) => (e.children = null, e.listSize = null, e[Symbol.toStringTag] = "FixedSizeList"))(_s.prototype);
var vs = class extends j {
	constructor(e, t = !1) {
		if (super(k.Map), this.children = [e], this.keysSorted = t, e && (e.name = "entries", e?.type?.children)) {
			let t = (e?.type)?.children[0];
			t && (t.name = "key");
			let n = (e?.type)?.children[1];
			n && (n.name = "value");
		}
	}
	get keyType() {
		return this.children[0].type.children[0].type;
	}
	get valueType() {
		return this.children[0].type.children[1].type;
	}
	get childType() {
		return this.children[0].type;
	}
	toString() {
		return `Map<{${this.children[0].type.children.map((e) => `${e.name}:${e.type}`).join(", ")}}>`;
	}
};
po = Symbol.toStringTag, vs[po] = ((e) => (e.children = null, e.keysSorted = null, e[Symbol.toStringTag] = "Map_"))(vs.prototype);
var ys = ((e) => () => ++e)(-1), bs = class extends j {
	constructor(e, t, n, r) {
		super(k.Dictionary), this.indices = t, this.dictionary = e, this.isOrdered = r || !1, this.id = n == null ? ys() : A(n);
	}
	get children() {
		return this.dictionary.children;
	}
	get valueType() {
		return this.dictionary;
	}
	get ArrayType() {
		return this.dictionary.ArrayType;
	}
	toString() {
		return `Dictionary<${this.indices}, ${this.dictionary}>`;
	}
};
mo = Symbol.toStringTag, bs[mo] = ((e) => (e.id = null, e.indices = null, e.isOrdered = null, e.dictionary = null, e[Symbol.toStringTag] = "Dictionary"))(bs.prototype);
function xs(e) {
	let t = e;
	switch (e.typeId) {
		case k.Decimal: return e.bitWidth / 32;
		case k.Interval: return 1 + t.unit;
		case k.FixedSizeList: return t.listSize;
		case k.FixedSizeBinary: return t.byteWidth;
		default: return 1;
	}
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/visitor.mjs
var M = class {
	visitMany(e, ...t) {
		return e.map((e, n) => this.visit(e, ...t.map((e) => e[n])));
	}
	visit(...e) {
		return this.getVisitFn(e[0], !1).apply(this, e);
	}
	getVisitFn(e, t = !0) {
		return Ss(this, e, t);
	}
	getVisitFnByTypeId(e, t = !0) {
		return Cs(this, e, t);
	}
	visitNull(e, ...t) {
		return null;
	}
	visitBool(e, ...t) {
		return null;
	}
	visitInt(e, ...t) {
		return null;
	}
	visitFloat(e, ...t) {
		return null;
	}
	visitUtf8(e, ...t) {
		return null;
	}
	visitLargeUtf8(e, ...t) {
		return null;
	}
	visitBinary(e, ...t) {
		return null;
	}
	visitLargeBinary(e, ...t) {
		return null;
	}
	visitFixedSizeBinary(e, ...t) {
		return null;
	}
	visitDate(e, ...t) {
		return null;
	}
	visitTimestamp(e, ...t) {
		return null;
	}
	visitTime(e, ...t) {
		return null;
	}
	visitDecimal(e, ...t) {
		return null;
	}
	visitList(e, ...t) {
		return null;
	}
	visitStruct(e, ...t) {
		return null;
	}
	visitUnion(e, ...t) {
		return null;
	}
	visitDictionary(e, ...t) {
		return null;
	}
	visitInterval(e, ...t) {
		return null;
	}
	visitDuration(e, ...t) {
		return null;
	}
	visitFixedSizeList(e, ...t) {
		return null;
	}
	visitMap(e, ...t) {
		return null;
	}
};
function Ss(e, t, n = !0) {
	return typeof t == "number" ? Cs(e, t, n) : typeof t == "string" && t in k ? Cs(e, k[t], n) : t && t instanceof j ? Cs(e, ws(t), n) : t?.type && t.type instanceof j ? Cs(e, ws(t.type), n) : Cs(e, k.NONE, n);
}
function Cs(e, t, n = !0) {
	let r = null;
	switch (t) {
		case k.Null:
			r = e.visitNull;
			break;
		case k.Bool:
			r = e.visitBool;
			break;
		case k.Int:
			r = e.visitInt;
			break;
		case k.Int8:
			r = e.visitInt8 || e.visitInt;
			break;
		case k.Int16:
			r = e.visitInt16 || e.visitInt;
			break;
		case k.Int32:
			r = e.visitInt32 || e.visitInt;
			break;
		case k.Int64:
			r = e.visitInt64 || e.visitInt;
			break;
		case k.Uint8:
			r = e.visitUint8 || e.visitInt;
			break;
		case k.Uint16:
			r = e.visitUint16 || e.visitInt;
			break;
		case k.Uint32:
			r = e.visitUint32 || e.visitInt;
			break;
		case k.Uint64:
			r = e.visitUint64 || e.visitInt;
			break;
		case k.Float:
			r = e.visitFloat;
			break;
		case k.Float16:
			r = e.visitFloat16 || e.visitFloat;
			break;
		case k.Float32:
			r = e.visitFloat32 || e.visitFloat;
			break;
		case k.Float64:
			r = e.visitFloat64 || e.visitFloat;
			break;
		case k.Utf8:
			r = e.visitUtf8;
			break;
		case k.LargeUtf8:
			r = e.visitLargeUtf8;
			break;
		case k.Binary:
			r = e.visitBinary;
			break;
		case k.LargeBinary:
			r = e.visitLargeBinary;
			break;
		case k.FixedSizeBinary:
			r = e.visitFixedSizeBinary;
			break;
		case k.Date:
			r = e.visitDate;
			break;
		case k.DateDay:
			r = e.visitDateDay || e.visitDate;
			break;
		case k.DateMillisecond:
			r = e.visitDateMillisecond || e.visitDate;
			break;
		case k.Timestamp:
			r = e.visitTimestamp;
			break;
		case k.TimestampSecond:
			r = e.visitTimestampSecond || e.visitTimestamp;
			break;
		case k.TimestampMillisecond:
			r = e.visitTimestampMillisecond || e.visitTimestamp;
			break;
		case k.TimestampMicrosecond:
			r = e.visitTimestampMicrosecond || e.visitTimestamp;
			break;
		case k.TimestampNanosecond:
			r = e.visitTimestampNanosecond || e.visitTimestamp;
			break;
		case k.Time:
			r = e.visitTime;
			break;
		case k.TimeSecond:
			r = e.visitTimeSecond || e.visitTime;
			break;
		case k.TimeMillisecond:
			r = e.visitTimeMillisecond || e.visitTime;
			break;
		case k.TimeMicrosecond:
			r = e.visitTimeMicrosecond || e.visitTime;
			break;
		case k.TimeNanosecond:
			r = e.visitTimeNanosecond || e.visitTime;
			break;
		case k.Decimal:
			r = e.visitDecimal;
			break;
		case k.List:
			r = e.visitList;
			break;
		case k.Struct:
			r = e.visitStruct;
			break;
		case k.Union:
			r = e.visitUnion;
			break;
		case k.DenseUnion:
			r = e.visitDenseUnion || e.visitUnion;
			break;
		case k.SparseUnion:
			r = e.visitSparseUnion || e.visitUnion;
			break;
		case k.Dictionary:
			r = e.visitDictionary;
			break;
		case k.Interval:
			r = e.visitInterval;
			break;
		case k.IntervalDayTime:
			r = e.visitIntervalDayTime || e.visitInterval;
			break;
		case k.IntervalYearMonth:
			r = e.visitIntervalYearMonth || e.visitInterval;
			break;
		case k.Duration:
			r = e.visitDuration;
			break;
		case k.DurationSecond:
			r = e.visitDurationSecond || e.visitDuration;
			break;
		case k.DurationMillisecond:
			r = e.visitDurationMillisecond || e.visitDuration;
			break;
		case k.DurationMicrosecond:
			r = e.visitDurationMicrosecond || e.visitDuration;
			break;
		case k.DurationNanosecond:
			r = e.visitDurationNanosecond || e.visitDuration;
			break;
		case k.FixedSizeList:
			r = e.visitFixedSizeList;
			break;
		case k.Map: r = e.visitMap;
	}
	if (typeof r == "function") return r;
	if (!n) return () => null;
	throw Error(`Unrecognized type '${k[t]}'`);
}
function ws(e) {
	switch (e.typeId) {
		case k.Null: return k.Null;
		case k.Int: {
			let { bitWidth: t, isSigned: n } = e;
			switch (t) {
				case 8: return n ? k.Int8 : k.Uint8;
				case 16: return n ? k.Int16 : k.Uint16;
				case 32: return n ? k.Int32 : k.Uint32;
				case 64: return n ? k.Int64 : k.Uint64;
			}
			return k.Int;
		}
		case k.Float:
			switch (e.precision) {
				case T.HALF: return k.Float16;
				case T.SINGLE: return k.Float32;
				case T.DOUBLE: return k.Float64;
			}
			return k.Float;
		case k.Binary: return k.Binary;
		case k.LargeBinary: return k.LargeBinary;
		case k.Utf8: return k.Utf8;
		case k.LargeUtf8: return k.LargeUtf8;
		case k.Bool: return k.Bool;
		case k.Decimal: return k.Decimal;
		case k.Time:
			switch (e.unit) {
				case E.SECOND: return k.TimeSecond;
				case E.MILLISECOND: return k.TimeMillisecond;
				case E.MICROSECOND: return k.TimeMicrosecond;
				case E.NANOSECOND: return k.TimeNanosecond;
			}
			return k.Time;
		case k.Timestamp:
			switch (e.unit) {
				case E.SECOND: return k.TimestampSecond;
				case E.MILLISECOND: return k.TimestampMillisecond;
				case E.MICROSECOND: return k.TimestampMicrosecond;
				case E.NANOSECOND: return k.TimestampNanosecond;
			}
			return k.Timestamp;
		case k.Date:
			switch (e.unit) {
				case gr.DAY: return k.DateDay;
				case gr.MILLISECOND: return k.DateMillisecond;
			}
			return k.Date;
		case k.Interval:
			switch (e.unit) {
				case _r.DAY_TIME: return k.IntervalDayTime;
				case _r.YEAR_MONTH: return k.IntervalYearMonth;
			}
			return k.Interval;
		case k.Duration:
			switch (e.unit) {
				case E.SECOND: return k.DurationSecond;
				case E.MILLISECOND: return k.DurationMillisecond;
				case E.MICROSECOND: return k.DurationMicrosecond;
				case E.NANOSECOND: return k.DurationNanosecond;
			}
			return k.Duration;
		case k.Map: return k.Map;
		case k.List: return k.List;
		case k.Struct: return k.Struct;
		case k.Union:
			switch (e.mode) {
				case w.Dense: return k.DenseUnion;
				case w.Sparse: return k.SparseUnion;
			}
			return k.Union;
		case k.FixedSizeBinary: return k.FixedSizeBinary;
		case k.FixedSizeList: return k.FixedSizeList;
		case k.Dictionary: return k.Dictionary;
	}
	throw Error(`Unrecognized type '${k[e.typeId]}'`);
}
M.prototype.visitInt8 = null, M.prototype.visitInt16 = null, M.prototype.visitInt32 = null, M.prototype.visitInt64 = null, M.prototype.visitUint8 = null, M.prototype.visitUint16 = null, M.prototype.visitUint32 = null, M.prototype.visitUint64 = null, M.prototype.visitFloat16 = null, M.prototype.visitFloat32 = null, M.prototype.visitFloat64 = null, M.prototype.visitDateDay = null, M.prototype.visitDateMillisecond = null, M.prototype.visitTimestampSecond = null, M.prototype.visitTimestampMillisecond = null, M.prototype.visitTimestampMicrosecond = null, M.prototype.visitTimestampNanosecond = null, M.prototype.visitTimeSecond = null, M.prototype.visitTimeMillisecond = null, M.prototype.visitTimeMicrosecond = null, M.prototype.visitTimeNanosecond = null, M.prototype.visitDenseUnion = null, M.prototype.visitSparseUnion = null, M.prototype.visitIntervalDayTime = null, M.prototype.visitIntervalYearMonth = null, M.prototype.visitDuration = null, M.prototype.visitDurationSecond = null, M.prototype.visitDurationMillisecond = null, M.prototype.visitDurationMicrosecond = null, M.prototype.visitDurationNanosecond = null;
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/util/math.mjs
var Ts = /* @__PURE__ */ new Float64Array(1), Es = new Uint32Array(Ts.buffer);
function ec(e) {
	let t = (e & 31744) >> 10, n = (e & 1023) / 1024, r = (-1) ** ((e & 32768) >> 15);
	switch (t) {
		case 31: return r * (n ? NaN : 1 / 0);
		case 0: return r * (n ? 6103515625e-14 * n : 0);
	}
	return r * 2 ** (t - 15) * (1 + n);
}
function tc(e) {
	if (e !== e) return 32256;
	Ts[0] = e;
	let t = (Es[1] & 0x80000000) >> 16 & 65535, n = Es[1] & 0x7ff00000, r = 0;
	return n >= 0x40f00000 ? Es[0] > 0 ? n = 31744 : (n = (n & 0x7c000000) >> 16, r = (Es[1] & 0xfffff) >> 10) : n <= 0x3f000000 ? (r = 1048576 + (Es[1] & 0xfffff), r = 1048576 + (r << (n >> 20) - 998) >> 21, n = 0) : (n = n - 0x3f000000 >> 10, r = (Es[1] & 0xfffff) + 512 >> 10), t | n | r & 65535;
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/visitor/set.mjs
var N = class extends M {};
function P(e) {
	return (t, n, r) => {
		if (t.setValid(n, r != null)) return e(t, n, r);
	};
}
var nc = (e, t, n) => {
	e[t] = Math.floor(n / 864e5);
}, rc = (e, t, n, r) => {
	if (n + 1 < t.length) {
		let i = A(t[n]), a = A(t[n + 1]);
		e.set(r.subarray(0, a - i), i);
	}
}, ic = ({ offset: e, values: t }, n, r) => {
	let i = e + n;
	r ? t[i >> 3] |= 1 << i % 8 : t[i >> 3] &= ~(1 << i % 8);
}, ac = ({ values: e }, t, n) => {
	e[t] = n;
}, oc = ({ values: e }, t, n) => {
	e[t] = n;
}, sc = ({ values: e }, t, n) => {
	e[t] = tc(n);
}, cc = (e, t, n) => {
	switch (e.type.precision) {
		case T.HALF: return sc(e, t, n);
		case T.SINGLE:
		case T.DOUBLE: return oc(e, t, n);
	}
}, lc = ({ values: e }, t, n) => {
	nc(e, t, n.valueOf());
}, uc = ({ values: e }, t, n) => {
	e[t] = BigInt(n);
}, dc = ({ stride: e, values: t }, n, r) => {
	t.set(r.subarray(0, e), e * n);
}, fc = ({ values: e, valueOffsets: t }, n, r) => rc(e, t, n, r), pc = ({ values: e, valueOffsets: t }, n, r) => rc(e, t, n, an(r)), mc = (e, t, n) => {
	e.type.unit === gr.DAY ? lc(e, t, n) : uc(e, t, n);
}, hc = ({ values: e }, t, n) => {
	e[t] = BigInt(n / 1e3);
}, gc = ({ values: e }, t, n) => {
	e[t] = BigInt(n);
}, _c = ({ values: e }, t, n) => {
	e[t] = BigInt(n * 1e3);
}, vc = ({ values: e }, t, n) => {
	e[t] = BigInt(n * 1e6);
}, yc = (e, t, n) => {
	switch (e.type.unit) {
		case E.SECOND: return hc(e, t, n);
		case E.MILLISECOND: return gc(e, t, n);
		case E.MICROSECOND: return _c(e, t, n);
		case E.NANOSECOND: return vc(e, t, n);
	}
}, bc = ({ values: e }, t, n) => {
	e[t] = n;
}, xc = ({ values: e }, t, n) => {
	e[t] = n;
}, Sc = ({ values: e }, t, n) => {
	e[t] = n;
}, Cc = ({ values: e }, t, n) => {
	e[t] = n;
}, wc = (e, t, n) => {
	switch (e.type.unit) {
		case E.SECOND: return bc(e, t, n);
		case E.MILLISECOND: return xc(e, t, n);
		case E.MICROSECOND: return Sc(e, t, n);
		case E.NANOSECOND: return Cc(e, t, n);
	}
}, Tc = ({ values: e, stride: t }, n, r) => {
	e.set(r.subarray(0, t), t * n);
}, Ec = (e, t, n) => {
	let r = e.children[0], i = e.valueOffsets, a = yl.getVisitFn(r);
	if (Array.isArray(n)) for (let e = -1, o = i[t], s = i[t + 1]; o < s;) a(r, o++, n[++e]);
	else for (let e = -1, o = i[t], s = i[t + 1]; o < s;) a(r, o++, n.get(++e));
}, el = (e, t, n) => {
	let r = e.children[0], { valueOffsets: i } = e, a = yl.getVisitFn(r), { [t]: o, [t + 1]: s } = i, c = n instanceof Map ? n.entries() : Object.entries(n);
	for (let e of c) if (a(r, o, e), ++o >= s) break;
}, tl = (e, t) => (n, r, i, a) => r && n(r, e, t[a]), nl = (e, t) => (n, r, i, a) => r && n(r, e, t.get(a)), rl = (e, t) => (n, r, i, a) => r && n(r, e, t.get(i.name)), il = (e, t) => (n, r, i, a) => r && n(r, e, t[i.name]), al = (e, t, n) => {
	let r = e.type.children.map((e) => yl.getVisitFn(e.type)), i = n instanceof Map ? rl(t, n) : n instanceof U ? nl(t, n) : Array.isArray(n) ? tl(t, n) : il(t, n);
	e.type.children.forEach((t, n) => i(r[n], e.children[n], t, n));
}, ol = (e, t, n) => {
	e.type.mode === w.Dense ? sl(e, t, n) : cl(e, t, n);
}, sl = (e, t, n) => {
	let r = e.type.typeIdToChildIndex[e.typeIds[t]], i = e.children[r];
	yl.visit(i, e.valueOffsets[t], n);
}, cl = (e, t, n) => {
	let r = e.type.typeIdToChildIndex[e.typeIds[t]], i = e.children[r];
	yl.visit(i, t, n);
}, ll = (e, t, n) => {
	var r;
	(r = e.dictionary) == null || r.set(e.values[t], n);
}, ul = (e, t, n) => {
	e.type.unit === _r.DAY_TIME ? dl(e, t, n) : fl(e, t, n);
}, dl = ({ values: e }, t, n) => {
	e.set(n.subarray(0, 2), 2 * t);
}, fl = ({ values: e }, t, n) => {
	e[t] = n[0] * 12 + n[1] % 12;
}, pl = ({ values: e }, t, n) => {
	e[t] = n;
}, ml = ({ values: e }, t, n) => {
	e[t] = n;
}, hl = ({ values: e }, t, n) => {
	e[t] = n;
}, gl = ({ values: e }, t, n) => {
	e[t] = n;
}, _l = (e, t, n) => {
	switch (e.type.unit) {
		case E.SECOND: return pl(e, t, n);
		case E.MILLISECOND: return ml(e, t, n);
		case E.MICROSECOND: return hl(e, t, n);
		case E.NANOSECOND: return gl(e, t, n);
	}
}, vl = (e, t, n) => {
	let { stride: r } = e, i = e.children[0], a = yl.getVisitFn(i);
	if (Array.isArray(n)) for (let e = -1, o = t * r; ++e < r;) a(i, o + e, n[e]);
	else for (let e = -1, o = t * r; ++e < r;) a(i, o + e, n.get(e));
};
N.prototype.visitBool = P(ic), N.prototype.visitInt = P(ac), N.prototype.visitInt8 = P(ac), N.prototype.visitInt16 = P(ac), N.prototype.visitInt32 = P(ac), N.prototype.visitInt64 = P(ac), N.prototype.visitUint8 = P(ac), N.prototype.visitUint16 = P(ac), N.prototype.visitUint32 = P(ac), N.prototype.visitUint64 = P(ac), N.prototype.visitFloat = P(cc), N.prototype.visitFloat16 = P(sc), N.prototype.visitFloat32 = P(oc), N.prototype.visitFloat64 = P(oc), N.prototype.visitUtf8 = P(pc), N.prototype.visitLargeUtf8 = P(pc), N.prototype.visitBinary = P(fc), N.prototype.visitLargeBinary = P(fc), N.prototype.visitFixedSizeBinary = P(dc), N.prototype.visitDate = P(mc), N.prototype.visitDateDay = P(lc), N.prototype.visitDateMillisecond = P(uc), N.prototype.visitTimestamp = P(yc), N.prototype.visitTimestampSecond = P(hc), N.prototype.visitTimestampMillisecond = P(gc), N.prototype.visitTimestampMicrosecond = P(_c), N.prototype.visitTimestampNanosecond = P(vc), N.prototype.visitTime = P(wc), N.prototype.visitTimeSecond = P(bc), N.prototype.visitTimeMillisecond = P(xc), N.prototype.visitTimeMicrosecond = P(Sc), N.prototype.visitTimeNanosecond = P(Cc), N.prototype.visitDecimal = P(Tc), N.prototype.visitList = P(Ec), N.prototype.visitStruct = P(al), N.prototype.visitUnion = P(ol), N.prototype.visitDenseUnion = P(sl), N.prototype.visitSparseUnion = P(cl), N.prototype.visitDictionary = P(ll), N.prototype.visitInterval = P(ul), N.prototype.visitIntervalDayTime = P(dl), N.prototype.visitIntervalYearMonth = P(fl), N.prototype.visitDuration = P(_l), N.prototype.visitDurationSecond = P(pl), N.prototype.visitDurationMillisecond = P(ml), N.prototype.visitDurationMicrosecond = P(hl), N.prototype.visitDurationNanosecond = P(gl), N.prototype.visitFixedSizeList = P(vl), N.prototype.visitMap = P(el);
var yl = new N(), bl = Symbol.for("parent"), xl = Symbol.for("rowIndex"), Sl = class {
	constructor(e, t) {
		return this[bl] = e, this[xl] = t, new Proxy(this, new wl());
	}
	toArray() {
		return Object.values(this.toJSON());
	}
	toJSON() {
		let e = this[xl], t = this[bl], n = t.type.children, r = {};
		for (let i = -1, a = n.length; ++i < a;) r[n[i].name] = pd.visit(t.children[i], e);
		return r;
	}
	toString() {
		return `{${[...this].map(([e, t]) => `${oa(e)}: ${oa(t)}`).join(", ")}}`;
	}
	[Symbol.for("nodejs.util.inspect.custom")]() {
		return this.toString();
	}
	[Symbol.iterator]() {
		return new Cl(this[bl], this[xl]);
	}
}, Cl = class {
	constructor(e, t) {
		this.childIndex = 0, this.children = e.children, this.rowIndex = t, this.childFields = e.type.children, this.numChildren = this.childFields.length;
	}
	[Symbol.iterator]() {
		return this;
	}
	next() {
		let e = this.childIndex;
		return e < this.numChildren ? (this.childIndex = e + 1, {
			done: !1,
			value: [this.childFields[e].name, pd.visit(this.children[e], this.rowIndex)]
		}) : {
			done: !0,
			value: null
		};
	}
};
Object.defineProperties(Sl.prototype, {
	[Symbol.toStringTag]: {
		enumerable: !1,
		configurable: !1,
		value: "Row"
	},
	[bl]: {
		writable: !0,
		enumerable: !1,
		configurable: !1,
		value: null
	},
	[xl]: {
		writable: !0,
		enumerable: !1,
		configurable: !1,
		value: -1
	}
});
var wl = class {
	isExtensible() {
		return !1;
	}
	deleteProperty() {
		return !1;
	}
	preventExtensions() {
		return !0;
	}
	ownKeys(e) {
		return e[bl].type.children.map((e) => e.name);
	}
	has(e, t) {
		return e[bl].type.children.findIndex((e) => e.name === t) !== -1;
	}
	getOwnPropertyDescriptor(e, t) {
		if (e[bl].type.children.findIndex((e) => e.name === t) !== -1) return {
			writable: !0,
			enumerable: !0,
			configurable: !0
		};
	}
	get(e, t) {
		if (Reflect.has(e, t)) return e[t];
		let n = e[bl].type.children.findIndex((e) => e.name === t);
		if (n !== -1) {
			let r = pd.visit(e[bl].children[n], e[xl]);
			return Reflect.set(e, t, r), r;
		}
	}
	set(e, t, n) {
		let r = e[bl].type.children.findIndex((e) => e.name === t);
		return r === -1 ? Reflect.has(e, t) || typeof t == "symbol" ? Reflect.set(e, t, n) : !1 : (yl.visit(e[bl].children[r], e[xl], n), Reflect.set(e, t, n));
	}
}, F = class extends M {};
function I(e) {
	return (t, n) => t.getValid(n) ? e(t, n) : null;
}
var Tl = (e, t) => 864e5 * e[t], El = (e, t) => null, eu = (e, t, n) => {
	if (n + 1 >= t.length) return null;
	let r = A(t[n]), i = A(t[n + 1]);
	return e.subarray(r, i);
}, tu = ({ offset: e, values: t }, n) => {
	let r = e + n;
	return !!(t[r >> 3] & 1 << r % 8);
}, nu = ({ values: e }, t) => Tl(e, t), ru = ({ values: e }, t) => A(e[t]), iu = ({ stride: e, values: t }, n) => t[e * n], au = ({ stride: e, values: t }, n) => ec(t[e * n]), ou = ({ values: e }, t) => e[t], su = ({ stride: e, values: t }, n) => t.subarray(e * n, e * (n + 1)), cu = ({ values: e, valueOffsets: t }, n) => eu(e, t, n), lu = ({ values: e, valueOffsets: t }, n) => {
	let r = eu(e, t, n);
	return r === null ? null : nn(r);
}, uu = ({ values: e }, t) => e[t], du = ({ type: e, values: t }, n) => e.precision === T.HALF ? ec(t[n]) : t[n], fu = (e, t) => e.type.unit === gr.DAY ? nu(e, t) : ru(e, t), pu = ({ values: e }, t) => 1e3 * A(e[t]), mu = ({ values: e }, t) => A(e[t]), hu = ({ values: e }, t) => sa(e[t], BigInt(1e3)), gu = ({ values: e }, t) => sa(e[t], BigInt(1e6)), _u = (e, t) => {
	switch (e.type.unit) {
		case E.SECOND: return pu(e, t);
		case E.MILLISECOND: return mu(e, t);
		case E.MICROSECOND: return hu(e, t);
		case E.NANOSECOND: return gu(e, t);
	}
}, vu = ({ values: e }, t) => e[t], yu = ({ values: e }, t) => e[t], bu = ({ values: e }, t) => e[t], xu = ({ values: e }, t) => e[t], Su = (e, t) => {
	switch (e.type.unit) {
		case E.SECOND: return vu(e, t);
		case E.MILLISECOND: return yu(e, t);
		case E.MICROSECOND: return bu(e, t);
		case E.NANOSECOND: return xu(e, t);
	}
}, Cu = ({ values: e, stride: t }, n) => va.decimal(e.subarray(t * n, t * (n + 1))), wu = (e, t) => {
	let { valueOffsets: n, stride: r, children: i } = e, { [t * r]: a, [t * r + 1]: o } = n;
	return new U([i[0].slice(a, o - a)]);
}, Tu = (e, t) => {
	let { valueOffsets: n, children: r } = e, { [t]: i, [t + 1]: a } = n;
	return new vd(r[0].slice(i, a - i));
}, Eu = (e, t) => new Sl(e, t), ed = (e, t) => e.type.mode === w.Dense ? td(e, t) : nd(e, t), td = (e, t) => {
	let n = e.type.typeIdToChildIndex[e.typeIds[t]], r = e.children[n];
	return pd.visit(r, e.valueOffsets[t]);
}, nd = (e, t) => {
	let n = e.type.typeIdToChildIndex[e.typeIds[t]], r = e.children[n];
	return pd.visit(r, t);
}, rd = (e, t) => e.dictionary?.get(e.values[t]), id = (e, t) => e.type.unit === _r.DAY_TIME ? ad(e, t) : od(e, t), ad = ({ values: e }, t) => e.subarray(2 * t, 2 * (t + 1)), od = ({ values: e }, t) => {
	let n = e[t], r = /* @__PURE__ */ new Int32Array(2);
	return r[0] = Math.trunc(n / 12), r[1] = Math.trunc(n % 12), r;
}, sd = ({ values: e }, t) => e[t], cd = ({ values: e }, t) => e[t], ld = ({ values: e }, t) => e[t], ud = ({ values: e }, t) => e[t], dd = (e, t) => {
	switch (e.type.unit) {
		case E.SECOND: return sd(e, t);
		case E.MILLISECOND: return cd(e, t);
		case E.MICROSECOND: return ld(e, t);
		case E.NANOSECOND: return ud(e, t);
	}
}, fd = (e, t) => {
	let { stride: n, children: r } = e;
	return new U([r[0].slice(t * n, n)]);
};
F.prototype.visitNull = I(El), F.prototype.visitBool = I(tu), F.prototype.visitInt = I(uu), F.prototype.visitInt8 = I(iu), F.prototype.visitInt16 = I(iu), F.prototype.visitInt32 = I(iu), F.prototype.visitInt64 = I(ou), F.prototype.visitUint8 = I(iu), F.prototype.visitUint16 = I(iu), F.prototype.visitUint32 = I(iu), F.prototype.visitUint64 = I(ou), F.prototype.visitFloat = I(du), F.prototype.visitFloat16 = I(au), F.prototype.visitFloat32 = I(iu), F.prototype.visitFloat64 = I(iu), F.prototype.visitUtf8 = I(lu), F.prototype.visitLargeUtf8 = I(lu), F.prototype.visitBinary = I(cu), F.prototype.visitLargeBinary = I(cu), F.prototype.visitFixedSizeBinary = I(su), F.prototype.visitDate = I(fu), F.prototype.visitDateDay = I(nu), F.prototype.visitDateMillisecond = I(ru), F.prototype.visitTimestamp = I(_u), F.prototype.visitTimestampSecond = I(pu), F.prototype.visitTimestampMillisecond = I(mu), F.prototype.visitTimestampMicrosecond = I(hu), F.prototype.visitTimestampNanosecond = I(gu), F.prototype.visitTime = I(Su), F.prototype.visitTimeSecond = I(vu), F.prototype.visitTimeMillisecond = I(yu), F.prototype.visitTimeMicrosecond = I(bu), F.prototype.visitTimeNanosecond = I(xu), F.prototype.visitDecimal = I(Cu), F.prototype.visitList = I(wu), F.prototype.visitStruct = I(Eu), F.prototype.visitUnion = I(ed), F.prototype.visitDenseUnion = I(td), F.prototype.visitSparseUnion = I(nd), F.prototype.visitDictionary = I(rd), F.prototype.visitInterval = I(id), F.prototype.visitIntervalDayTime = I(ad), F.prototype.visitIntervalYearMonth = I(od), F.prototype.visitDuration = I(dd), F.prototype.visitDurationSecond = I(sd), F.prototype.visitDurationMillisecond = I(cd), F.prototype.visitDurationMicrosecond = I(ld), F.prototype.visitDurationNanosecond = I(ud), F.prototype.visitFixedSizeList = I(fd), F.prototype.visitMap = I(Tu);
var pd = new F(), md = Symbol.for("keys"), hd = Symbol.for("vals"), gd = Symbol.for("kKeysAsStrings"), _d = Symbol.for("_kKeysAsStrings"), vd = class {
	constructor(e) {
		return this[md] = new U([e.children[0]]).memoize(), this[hd] = e.children[1], new Proxy(this, new bd());
	}
	get [gd]() {
		return this[_d] || (this[_d] = Array.from(this[md].toArray(), String));
	}
	[Symbol.iterator]() {
		return new yd(this[md], this[hd]);
	}
	get size() {
		return this[md].length;
	}
	toArray() {
		return Object.values(this.toJSON());
	}
	toJSON() {
		let e = this[md], t = this[hd], n = {};
		for (let r = -1, i = e.length; ++r < i;) n[e.get(r)] = pd.visit(t, r);
		return n;
	}
	toString() {
		return `{${[...this].map(([e, t]) => `${oa(e)}: ${oa(t)}`).join(", ")}}`;
	}
	[Symbol.for("nodejs.util.inspect.custom")]() {
		return this.toString();
	}
}, yd = class {
	constructor(e, t) {
		this.keys = e, this.vals = t, this.keyIndex = 0, this.numKeys = e.length;
	}
	[Symbol.iterator]() {
		return this;
	}
	next() {
		let e = this.keyIndex;
		return e === this.numKeys ? {
			done: !0,
			value: null
		} : (this.keyIndex++, {
			done: !1,
			value: [this.keys.get(e), pd.visit(this.vals, e)]
		});
	}
}, bd = class {
	isExtensible() {
		return !1;
	}
	deleteProperty() {
		return !1;
	}
	preventExtensions() {
		return !0;
	}
	ownKeys(e) {
		return e[gd];
	}
	has(e, t) {
		return e[gd].includes(t);
	}
	getOwnPropertyDescriptor(e, t) {
		if (e[gd].indexOf(t) !== -1) return {
			writable: !0,
			enumerable: !0,
			configurable: !0
		};
	}
	get(e, t) {
		if (Reflect.has(e, t)) return e[t];
		let n = e[gd].indexOf(t);
		if (n !== -1) {
			let r = pd.visit(Reflect.get(e, hd), n);
			return Reflect.set(e, t, r), r;
		}
	}
	set(e, t, n) {
		let r = e[gd].indexOf(t);
		return r === -1 ? Reflect.has(e, t) ? Reflect.set(e, t, n) : !1 : (yl.visit(Reflect.get(e, hd), r, n), Reflect.set(e, t, n));
	}
};
Object.defineProperties(vd.prototype, {
	[Symbol.toStringTag]: {
		enumerable: !1,
		configurable: !1,
		value: "Row"
	},
	[md]: {
		writable: !0,
		enumerable: !1,
		configurable: !1,
		value: null
	},
	[hd]: {
		writable: !0,
		enumerable: !1,
		configurable: !1,
		value: null
	},
	[_d]: {
		writable: !0,
		enumerable: !1,
		configurable: !1,
		value: null
	}
});
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/util/vector.mjs
var xd;
function Sd(e, t, n, r) {
	let { length: i = 0 } = e, a = typeof t == "number" ? t : 0, o = typeof n == "number" ? n : i;
	return a < 0 && (a = (a % i + i) % i), o < 0 && (o = (o % i + i) % i), o < a && (xd = a, a = o, o = xd), o > i && (o = i), r ? r(e, a, o) : [a, o];
}
var Cd = (e, t) => e < 0 ? t + e : e, wd = (e) => e !== e;
function Td(e) {
	if (typeof e != "object" || !e) return wd(e) ? wd : (t) => t === e;
	if (e instanceof Date) {
		let t = e.valueOf();
		return (e) => e instanceof Date && e.valueOf() === t;
	}
	return ArrayBuffer.isView(e) ? (t) => t ? sr(e, t) : !1 : e instanceof Map ? ef(e) : Array.isArray(e) ? Ed(e) : e instanceof U ? tf(e) : nf(e, !0);
}
function Ed(e) {
	let t = [];
	for (let n = -1, r = e.length; ++n < r;) t[n] = Td(e[n]);
	return rf(t);
}
function ef(e) {
	let t = -1, n = [];
	for (let r of e.values()) n[++t] = Td(r);
	return rf(n);
}
function tf(e) {
	let t = [];
	for (let n = -1, r = e.length; ++n < r;) t[n] = Td(e.get(n));
	return rf(t);
}
function nf(e, t = !1) {
	let n = Object.keys(e);
	if (!t && n.length === 0) return () => !1;
	let r = [];
	for (let t = -1, i = n.length; ++t < i;) r[t] = Td(e[n[t]]);
	return rf(r, n);
}
function rf(e, t) {
	return (n) => {
		if (!n || typeof n != "object") return !1;
		switch (n.constructor) {
			case Array: return af(e, n);
			case Map: return sf(e, n, n.keys());
			case vd:
			case Sl:
			case Object:
			case void 0: return sf(e, n, t || Object.keys(n));
		}
		return n instanceof U && of(e, n);
	};
}
function af(e, t) {
	let n = e.length;
	if (t.length !== n) return !1;
	for (let r = -1; ++r < n;) if (!e[r](t[r])) return !1;
	return !0;
}
function of(e, t) {
	let n = e.length;
	if (t.length !== n) return !1;
	for (let r = -1; ++r < n;) if (!e[r](t.get(r))) return !1;
	return !0;
}
function sf(e, t, n) {
	let r = n[Symbol.iterator](), i = t instanceof Map ? t.keys() : Object.keys(t)[Symbol.iterator](), a = t instanceof Map ? t.values() : Object.values(t)[Symbol.iterator](), o = 0, s = e.length, c = a.next(), l = r.next(), u = i.next();
	for (; o < s && !l.done && !u.done && !c.done && l.value === u.value && e[o](c.value); ++o, l = r.next(), u = i.next(), c = a.next());
	return o === s && l.done && u.done && c.done ? !0 : (r.return && r.return(), i.return && i.return(), a.return && a.return(), !1);
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/util/bit.mjs
function cf(e, t, n, r) {
	return !!(n & 1 << r);
}
function lf(e, t, n, r) {
	return (n & 1 << r) >> r;
}
function uf(e, t, n) {
	let r = n.byteLength + 7 & -8;
	if (e > 0 || n.byteLength < r) {
		let i = new Uint8Array(r);
		return i.set(e % 8 == 0 ? n.subarray(e >> 3) : df(new ff(n, e, t, null, cf)).subarray(0, r)), i;
	}
	return n;
}
function df(e) {
	let t = [], n = 0, r = 0, i = 0;
	for (let a of e) a && (i |= 1 << r), ++r === 8 && (t[n++] = i, i = r = 0);
	(n === 0 || r > 0) && (t[n++] = i);
	let a = new Uint8Array(t.length + 7 & -8);
	return a.set(t), a;
}
var ff = class {
	constructor(e, t, n, r, i) {
		this.bytes = e, this.length = n, this.context = r, this.get = i, this.bit = t % 8, this.byteIndex = t >> 3, this.byte = e[this.byteIndex++], this.index = 0;
	}
	next() {
		return this.index < this.length ? (this.bit === 8 && (this.bit = 0, this.byte = this.bytes[this.byteIndex++]), { value: this.get(this.context, this.index++, this.byte, this.bit++) }) : {
			done: !0,
			value: null
		};
	}
	[Symbol.iterator]() {
		return this;
	}
};
function pf(e, t, n) {
	if (n - t <= 0) return 0;
	if (n - t < 8) {
		let r = 0;
		for (let i of new ff(e, t, n - t, e, lf)) r += i;
		return r;
	}
	let r = n >> 3 << 3, i = t + (t % 8 == 0 ? 0 : 8 - t % 8);
	return pf(e, t, i) + pf(e, r, n) + mf(e, i >> 3, r - i >> 3);
}
function mf(e, t, n) {
	let r = 0, i = Math.trunc(t), a = new DataView(e.buffer, e.byteOffset, e.byteLength), o = n === void 0 ? e.byteLength : i + n;
	for (; o - i >= 4;) r += hf(a.getUint32(i)), i += 4;
	for (; o - i >= 2;) r += hf(a.getUint16(i)), i += 2;
	for (; o - i >= 1;) r += hf(a.getUint8(i)), i += 1;
	return r;
}
function hf(e) {
	let t = Math.trunc(e);
	return t -= t >>> 1 & 0x55555555, ((t = (t & 858993459) + (t >>> 2 & 858993459)) + (t >>> 4) & 0xf0f0f0f) * 16843009 >>> 24;
}
var L = class e {
	get typeId() {
		return this.type.typeId;
	}
	get ArrayType() {
		return this.type.ArrayType;
	}
	get buffers() {
		return [
			this.valueOffsets,
			this.values,
			this.nullBitmap,
			this.typeIds
		];
	}
	get nullable() {
		if (this._nullCount !== 0) {
			let { type: e } = this;
			return j.isSparseUnion(e) || j.isDenseUnion(e) ? this.children.some((e) => e.nullable) : this.nullBitmap && this.nullBitmap.byteLength > 0;
		}
		return !0;
	}
	get byteLength() {
		let e = 0, { valueOffsets: t, values: n, nullBitmap: r, typeIds: i } = this;
		return t && (e += t.byteLength), n && (e += n.byteLength), r && (e += r.byteLength), i && (e += i.byteLength), this.children.reduce((e, t) => e + t.byteLength, e);
	}
	get nullCount() {
		if (j.isUnion(this.type)) return this.children.reduce((e, t) => e + t.nullCount, 0);
		let e = this._nullCount, t;
		return e <= -1 && (t = this.nullBitmap) && (this._nullCount = e = t.length === 0 ? 0 : this.length - pf(t, this.offset, this.offset + this.length)), e;
	}
	constructor(t, n, r, i, a, o = [], s) {
		this.type = t, this.children = o, this.dictionary = s, this.offset = Math.floor(Math.max(n || 0, 0)), this.length = Math.floor(Math.max(r || 0, 0)), this._nullCount = Math.floor(Math.max(i || 0, -1));
		let c;
		a instanceof e ? (this.stride = a.stride, this.values = a.values, this.typeIds = a.typeIds, this.nullBitmap = a.nullBitmap, this.valueOffsets = a.valueOffsets) : (this.stride = xs(t), a && ((c = a[0]) && (this.valueOffsets = c), (c = a[1]) && (this.values = c), (c = a[2]) && (this.nullBitmap = c), c = a[3]) && (this.typeIds = c));
	}
	getValid(e) {
		let { type: t } = this;
		if (j.isUnion(t)) {
			let n = t, r = this.children[n.typeIdToChildIndex[this.typeIds[e]]], i = n.mode === w.Dense ? this.valueOffsets[e] : e;
			return r.getValid(i);
		}
		if (this.nullable && this.nullCount > 0) {
			let t = this.offset + e;
			return !!(this.nullBitmap[t >> 3] & 1 << t % 8);
		}
		return !0;
	}
	setValid(e, t) {
		let n, { type: r } = this;
		if (j.isUnion(r)) {
			let i = r, a = this.children[i.typeIdToChildIndex[this.typeIds[e]]], o = i.mode === w.Dense ? this.valueOffsets[e] : e;
			n = a.getValid(o), a.setValid(o, t);
		} else {
			let { nullBitmap: r } = this, { offset: i, length: a } = this, o = i + e, s = 1 << o % 8, c = o >> 3;
			(!r || r.byteLength <= c) && (r = new Uint8Array((i + a + 63 & -64) >> 3).fill(255), this.nullCount > 0 ? (r.set(uf(i, a, this.nullBitmap), 0), Object.assign(this, { nullBitmap: r })) : Object.assign(this, {
				nullBitmap: r,
				_nullCount: 0
			}));
			let l = r[c];
			n = (l & s) !== 0, r[c] = t ? l | s : l & ~s;
		}
		return n !== !!t && (this._nullCount = this.nullCount + (t ? -1 : 1)), t;
	}
	clone(t = this.type, n = this.offset, r = this.length, i = this._nullCount, a = this, o = this.children) {
		return new e(t, n, r, i, a, o, this.dictionary);
	}
	slice(e, t) {
		let { stride: n, typeId: r, children: i } = this, a = (this._nullCount === 0) - 1, o = r === 16 ? n : 1, s = this._sliceBuffers(e, t, n, r);
		return this.clone(this.type, this.offset + e, t, a, s, i.length === 0 || this.valueOffsets ? i : this._sliceChildren(i, o * e, o * t));
	}
	_changeLengthAndBackfillNullBitmap(e) {
		if (this.typeId === k.Null) return this.clone(this.type, 0, e, 0);
		let { length: t, nullCount: n } = this, r = new Uint8Array((e + 63 & -64) >> 3).fill(255, 0, t >> 3);
		r[t >> 3] = (1 << t - (t & -8)) - 1, n > 0 && r.set(uf(this.offset, t, this.nullBitmap), 0);
		let i = this.buffers;
		return i[ia.VALIDITY] = r, this.clone(this.type, 0, e, n + (e - t), i);
	}
	_sliceBuffers(e, t, n, r) {
		let i, { buffers: a } = this;
		return (i = a[ia.TYPE]) && (a[ia.TYPE] = i.subarray(e, e + t)), (i = a[ia.OFFSET]) && (a[ia.OFFSET] = i.subarray(e, e + t + 1)) || (i = a[ia.DATA]) && (a[ia.DATA] = r === 6 ? i : i.subarray(n * e, n * (e + t))), a;
	}
	_sliceChildren(e, t, n) {
		return e.map((e) => e.slice(t, n));
	}
};
L.prototype.children = Object.freeze([]);
var gf = new class e extends M {
	visit(e) {
		return this.getVisitFn(e.type).call(this, e);
	}
	visitNull(e) {
		let { type: t, offset: n = 0, length: r = 0 } = e;
		return new L(t, n, r, r);
	}
	visitBool(e) {
		let { type: t, offset: n = 0 } = e, r = S(e.nullBitmap), i = x(t.ArrayType, e.data), { length: a = i.length >> 3, nullCount: o = e.nullBitmap ? -1 : 0 } = e;
		return new L(t, n, a, o, [
			void 0,
			i,
			r
		]);
	}
	visitInt(e) {
		let { type: t, offset: n = 0 } = e, r = S(e.nullBitmap), i = x(t.ArrayType, e.data), { length: a = i.length, nullCount: o = e.nullBitmap ? -1 : 0 } = e;
		return new L(t, n, a, o, [
			void 0,
			i,
			r
		]);
	}
	visitFloat(e) {
		let { type: t, offset: n = 0 } = e, r = S(e.nullBitmap), i = x(t.ArrayType, e.data), { length: a = i.length, nullCount: o = e.nullBitmap ? -1 : 0 } = e;
		return new L(t, n, a, o, [
			void 0,
			i,
			r
		]);
	}
	visitUtf8(e) {
		let { type: t, offset: n = 0 } = e, r = S(e.data), i = S(e.nullBitmap), a = En(e.valueOffsets), { length: o = a.length - 1, nullCount: s = e.nullBitmap ? -1 : 0 } = e;
		return new L(t, n, o, s, [
			a,
			r,
			i
		]);
	}
	visitLargeUtf8(e) {
		let { type: t, offset: n = 0 } = e, r = S(e.data), i = S(e.nullBitmap), a = er(e.valueOffsets), { length: o = a.length - 1, nullCount: s = e.nullBitmap ? -1 : 0 } = e;
		return new L(t, n, o, s, [
			a,
			r,
			i
		]);
	}
	visitBinary(e) {
		let { type: t, offset: n = 0 } = e, r = S(e.data), i = S(e.nullBitmap), a = En(e.valueOffsets), { length: o = a.length - 1, nullCount: s = e.nullBitmap ? -1 : 0 } = e;
		return new L(t, n, o, s, [
			a,
			r,
			i
		]);
	}
	visitLargeBinary(e) {
		let { type: t, offset: n = 0 } = e, r = S(e.data), i = S(e.nullBitmap), a = er(e.valueOffsets), { length: o = a.length - 1, nullCount: s = e.nullBitmap ? -1 : 0 } = e;
		return new L(t, n, o, s, [
			a,
			r,
			i
		]);
	}
	visitFixedSizeBinary(e) {
		let { type: t, offset: n = 0 } = e, r = S(e.nullBitmap), i = x(t.ArrayType, e.data), { length: a = i.length / xs(t), nullCount: o = e.nullBitmap ? -1 : 0 } = e;
		return new L(t, n, a, o, [
			void 0,
			i,
			r
		]);
	}
	visitDate(e) {
		let { type: t, offset: n = 0 } = e, r = S(e.nullBitmap), i = x(t.ArrayType, e.data), { length: a = i.length / xs(t), nullCount: o = e.nullBitmap ? -1 : 0 } = e;
		return new L(t, n, a, o, [
			void 0,
			i,
			r
		]);
	}
	visitTimestamp(e) {
		let { type: t, offset: n = 0 } = e, r = S(e.nullBitmap), i = x(t.ArrayType, e.data), { length: a = i.length / xs(t), nullCount: o = e.nullBitmap ? -1 : 0 } = e;
		return new L(t, n, a, o, [
			void 0,
			i,
			r
		]);
	}
	visitTime(e) {
		let { type: t, offset: n = 0 } = e, r = S(e.nullBitmap), i = x(t.ArrayType, e.data), { length: a = i.length / xs(t), nullCount: o = e.nullBitmap ? -1 : 0 } = e;
		return new L(t, n, a, o, [
			void 0,
			i,
			r
		]);
	}
	visitDecimal(e) {
		let { type: t, offset: n = 0 } = e, r = S(e.nullBitmap), i = x(t.ArrayType, e.data), { length: a = i.length / xs(t), nullCount: o = e.nullBitmap ? -1 : 0 } = e;
		return new L(t, n, a, o, [
			void 0,
			i,
			r
		]);
	}
	visitList(e) {
		let { type: t, offset: n = 0, child: r } = e, i = S(e.nullBitmap), a = En(e.valueOffsets), { length: o = a.length - 1, nullCount: s = e.nullBitmap ? -1 : 0 } = e;
		return new L(t, n, o, s, [
			a,
			void 0,
			i
		], [r]);
	}
	visitStruct(e) {
		let { type: t, offset: n = 0, children: r = [] } = e, i = S(e.nullBitmap), { length: a = r.reduce((e, { length: t }) => Math.max(e, t), 0), nullCount: o = e.nullBitmap ? -1 : 0 } = e;
		return new L(t, n, a, o, [
			void 0,
			void 0,
			i
		], r);
	}
	visitUnion(e) {
		let { type: t, offset: n = 0, children: r = [] } = e, i = x(t.ArrayType, e.typeIds), { length: a = i.length, nullCount: o = -1 } = e;
		return j.isSparseUnion(t) ? new L(t, n, a, o, [
			void 0,
			void 0,
			void 0,
			i
		], r) : new L(t, n, a, o, [
			En(e.valueOffsets),
			void 0,
			void 0,
			i
		], r);
	}
	visitDictionary(t) {
		let { type: n, offset: r = 0 } = t, i = S(t.nullBitmap), a = x(n.indices.ArrayType, t.data), { dictionary: o = new U([new e().visit({ type: n.dictionary })]) } = t, { length: s = a.length, nullCount: c = t.nullBitmap ? -1 : 0 } = t;
		return new L(n, r, s, c, [
			void 0,
			a,
			i
		], [], o);
	}
	visitInterval(e) {
		let { type: t, offset: n = 0 } = e, r = S(e.nullBitmap), i = x(t.ArrayType, e.data), { length: a = i.length / xs(t), nullCount: o = e.nullBitmap ? -1 : 0 } = e;
		return new L(t, n, a, o, [
			void 0,
			i,
			r
		]);
	}
	visitDuration(e) {
		let { type: t, offset: n = 0 } = e, r = S(e.nullBitmap), i = x(t.ArrayType, e.data), { length: a = i.length, nullCount: o = e.nullBitmap ? -1 : 0 } = e;
		return new L(t, n, a, o, [
			void 0,
			i,
			r
		]);
	}
	visitFixedSizeList(t) {
		let { type: n, offset: r = 0, child: i = new e().visit({ type: n.valueType }) } = t, a = S(t.nullBitmap), { length: o = i.length / xs(n), nullCount: s = t.nullBitmap ? -1 : 0 } = t;
		return new L(n, r, o, s, [
			void 0,
			void 0,
			a
		], [i]);
	}
	visitMap(t) {
		let { type: n, offset: r = 0, child: i = new e().visit({ type: n.childType }) } = t, a = S(t.nullBitmap), o = En(t.valueOffsets), { length: s = o.length - 1, nullCount: c = t.nullBitmap ? -1 : 0 } = t;
		return new L(n, r, s, c, [
			o,
			void 0,
			a
		], [i]);
	}
}();
function R(e) {
	return gf.visit(e);
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/util/chunk.mjs
var _f = class {
	constructor(e = 0, t) {
		this.numChunks = e, this.getChunkIterator = t, this.chunkIndex = 0, this.chunkIterator = this.getChunkIterator(0);
	}
	next() {
		for (; this.chunkIndex < this.numChunks;) {
			let e = this.chunkIterator.next();
			if (!e.done) return e;
			++this.chunkIndex < this.numChunks && (this.chunkIterator = this.getChunkIterator(this.chunkIndex));
		}
		return {
			done: !0,
			value: null
		};
	}
	[Symbol.iterator]() {
		return this;
	}
};
function vf(e) {
	return e.some((e) => e.nullable);
}
function yf(e) {
	return e.reduce((e, t) => e + t.nullCount, 0);
}
function bf(e) {
	return e.reduce((e, t, n) => (e[n + 1] = e[n] + t.length, e), new Uint32Array(e.length + 1));
}
function xf(e, t, n, r) {
	let i = [];
	for (let a = -1, o = e.length; ++a < o;) {
		let o = e[a], s = t[a], { length: c } = o;
		if (s >= r) break;
		if (n >= s + c) continue;
		if (s >= n && s + c <= r) {
			i.push(o);
			continue;
		}
		let l = Math.max(0, n - s), u = Math.min(r - s, c);
		i.push(o.slice(l, u - l));
	}
	return i.length === 0 && i.push(e[0].slice(0, 0)), i;
}
function Sf(e, t, n, r) {
	let i = 0, a = 0, o = t.length - 1;
	do {
		if (i >= o - 1) return n < t[o] ? r(e, i, n - t[i]) : null;
		a = i + Math.trunc((o - i) * .5), n < t[a] ? o = a : i = a;
	} while (i < o);
}
function Cf(e, t) {
	return e.getValid(t);
}
function wf(e) {
	function t(t, n, r) {
		return e(t[n], r);
	}
	return function(e) {
		return Sf(this.data, this._offsets, e, t);
	};
}
function Tf(e) {
	let t;
	function n(n, r, i) {
		return e(n[r], i, t);
	}
	return function(e, r) {
		let i = this.data;
		t = r;
		let a = Sf(i, this._offsets, e, n);
		return t = void 0, a;
	};
}
function Ef(e) {
	let t;
	function n(n, r, i) {
		let a = i, o = 0, s = 0;
		for (let i = r - 1, c = n.length; ++i < c;) {
			let r = n[i];
			if (~(o = e(r, t, a))) return s + o;
			a = 0, s += r.length;
		}
		return -1;
	}
	return function(e, r) {
		t = e;
		let i = this.data, a = typeof r == "number" ? Sf(i, this._offsets, r, n) : n(i, 0, 0);
		return t = void 0, a;
	};
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/visitor/indexof.mjs
var z = class extends M {};
function ep(e, t) {
	let { nullBitmap: n } = e;
	if (!n || e.nullCount <= 0) return -1;
	let r = 0;
	for (let i of new ff(n, e.offset + (t || 0), e.length, n, cf)) {
		if (!i) return r;
		++r;
	}
	return -1;
}
function B(e, t, n) {
	if (t === void 0) return -1;
	if (t === null) switch (e.typeId) {
		case k.Union:
		case k.Dictionary: break;
		default: return ep(e, n);
	}
	let r = pd.getVisitFn(e), i = Td(t);
	for (let t = (n || 0) - 1, a = e.length; ++t < a;) if (i(r(e, t))) return t;
	return -1;
}
function tp(e, t, n) {
	let r = pd.getVisitFn(e), i = Td(t);
	for (let t = (n || 0) - 1, a = e.length; ++t < a;) if (i(r(e, t))) return t;
	return -1;
}
z.prototype.visitNull = function(e, t) {
	return t === null && e.length > 0 ? 0 : -1;
}, z.prototype.visitBool = B, z.prototype.visitInt = B, z.prototype.visitInt8 = B, z.prototype.visitInt16 = B, z.prototype.visitInt32 = B, z.prototype.visitInt64 = B, z.prototype.visitUint8 = B, z.prototype.visitUint16 = B, z.prototype.visitUint32 = B, z.prototype.visitUint64 = B, z.prototype.visitFloat = B, z.prototype.visitFloat16 = B, z.prototype.visitFloat32 = B, z.prototype.visitFloat64 = B, z.prototype.visitUtf8 = B, z.prototype.visitLargeUtf8 = B, z.prototype.visitBinary = B, z.prototype.visitLargeBinary = B, z.prototype.visitFixedSizeBinary = B, z.prototype.visitDate = B, z.prototype.visitDateDay = B, z.prototype.visitDateMillisecond = B, z.prototype.visitTimestamp = B, z.prototype.visitTimestampSecond = B, z.prototype.visitTimestampMillisecond = B, z.prototype.visitTimestampMicrosecond = B, z.prototype.visitTimestampNanosecond = B, z.prototype.visitTime = B, z.prototype.visitTimeSecond = B, z.prototype.visitTimeMillisecond = B, z.prototype.visitTimeMicrosecond = B, z.prototype.visitTimeNanosecond = B, z.prototype.visitDecimal = B, z.prototype.visitList = B, z.prototype.visitStruct = B, z.prototype.visitUnion = B, z.prototype.visitDenseUnion = tp, z.prototype.visitSparseUnion = tp, z.prototype.visitDictionary = B, z.prototype.visitInterval = B, z.prototype.visitIntervalDayTime = B, z.prototype.visitIntervalYearMonth = B, z.prototype.visitDuration = B, z.prototype.visitDurationSecond = B, z.prototype.visitDurationMillisecond = B, z.prototype.visitDurationMicrosecond = B, z.prototype.visitDurationNanosecond = B, z.prototype.visitFixedSizeList = B, z.prototype.visitMap = B;
var np = new z(), V = class extends M {};
function H(e) {
	let { type: t } = e;
	if (e.nullCount === 0 && e.stride === 1 && (j.isInt(t) && t.bitWidth !== 64 || j.isTime(t) && t.bitWidth !== 64 || j.isFloat(t) && t.precision !== T.HALF)) return new _f(e.data.length, (t) => {
		let n = e.data[t];
		return n.values.subarray(0, n.length)[Symbol.iterator]();
	});
	let n = 0;
	return new _f(e.data.length, (t) => {
		let r = e.data[t].length, i = e.slice(n, n + r);
		return n += r, new rp(i);
	});
}
var rp = class {
	constructor(e) {
		this.vector = e, this.index = 0;
	}
	next() {
		return this.index < this.vector.length ? { value: this.vector.get(this.index++) } : {
			done: !0,
			value: null
		};
	}
	[Symbol.iterator]() {
		return this;
	}
};
V.prototype.visitNull = H, V.prototype.visitBool = H, V.prototype.visitInt = H, V.prototype.visitInt8 = H, V.prototype.visitInt16 = H, V.prototype.visitInt32 = H, V.prototype.visitInt64 = H, V.prototype.visitUint8 = H, V.prototype.visitUint16 = H, V.prototype.visitUint32 = H, V.prototype.visitUint64 = H, V.prototype.visitFloat = H, V.prototype.visitFloat16 = H, V.prototype.visitFloat32 = H, V.prototype.visitFloat64 = H, V.prototype.visitUtf8 = H, V.prototype.visitLargeUtf8 = H, V.prototype.visitBinary = H, V.prototype.visitLargeBinary = H, V.prototype.visitFixedSizeBinary = H, V.prototype.visitDate = H, V.prototype.visitDateDay = H, V.prototype.visitDateMillisecond = H, V.prototype.visitTimestamp = H, V.prototype.visitTimestampSecond = H, V.prototype.visitTimestampMillisecond = H, V.prototype.visitTimestampMicrosecond = H, V.prototype.visitTimestampNanosecond = H, V.prototype.visitTime = H, V.prototype.visitTimeSecond = H, V.prototype.visitTimeMillisecond = H, V.prototype.visitTimeMicrosecond = H, V.prototype.visitTimeNanosecond = H, V.prototype.visitDecimal = H, V.prototype.visitList = H, V.prototype.visitStruct = H, V.prototype.visitUnion = H, V.prototype.visitDenseUnion = H, V.prototype.visitSparseUnion = H, V.prototype.visitDictionary = H, V.prototype.visitInterval = H, V.prototype.visitIntervalDayTime = H, V.prototype.visitIntervalYearMonth = H, V.prototype.visitDuration = H, V.prototype.visitDurationSecond = H, V.prototype.visitDurationMillisecond = H, V.prototype.visitDurationMicrosecond = H, V.prototype.visitDurationNanosecond = H, V.prototype.visitFixedSizeList = H, V.prototype.visitMap = H;
var ip = new V(), ap, op = {}, sp = {}, U = class e {
	constructor(t) {
		let n = t[0] instanceof e ? t.flatMap((e) => e.data) : t;
		if (n.length === 0 || n.some((e) => !(e instanceof L))) throw TypeError("Vector constructor expects an Array of Data instances.");
		let r = n[0]?.type;
		switch (n.length) {
			case 0:
				this._offsets = [0];
				break;
			case 1: {
				let { get: e, set: t, indexOf: i } = op[r.typeId], a = n[0];
				this.isValid = (e) => Cf(a, e), this.get = (t) => e(a, t), this.set = (e, n) => t(a, e, n), this.indexOf = (e) => i(a, e), this._offsets = [0, a.length];
				break;
			}
			default: Object.setPrototypeOf(this, sp[r.typeId]), this._offsets = bf(n);
		}
		this.data = n, this.type = r, this.stride = xs(r), this.numChildren = r.children?.length ?? 0, this.length = this._offsets.at(-1);
	}
	get byteLength() {
		return this.data.reduce((e, t) => e + t.byteLength, 0);
	}
	get nullable() {
		return vf(this.data);
	}
	get nullCount() {
		return yf(this.data);
	}
	get ArrayType() {
		return this.type.ArrayType;
	}
	get [Symbol.toStringTag]() {
		return `${this.VectorName}<${this.type[Symbol.toStringTag]}>`;
	}
	get VectorName() {
		return `${k[this.type.typeId]}Vector`;
	}
	isValid(e) {
		return !1;
	}
	get(e) {
		return null;
	}
	at(e) {
		return this.get(Cd(e, this.length));
	}
	set(e, t) {}
	indexOf(e, t) {
		return -1;
	}
	includes(e, t) {
		return this.indexOf(e, t) > -1;
	}
	[Symbol.iterator]() {
		return ip.visit(this);
	}
	concat(...t) {
		return new e(this.data.concat(t.flatMap((e) => e.data).flat(1e400)));
	}
	slice(t, n) {
		return new e(Sd(this, t, n, ({ data: e, _offsets: t }, n, r) => xf(e, t, n, r)));
	}
	toJSON() {
		return [...this];
	}
	toArray() {
		let { type: e, data: t, length: n, stride: r, ArrayType: i } = this;
		switch (e.typeId) {
			case k.Int:
			case k.Float:
			case k.Decimal:
			case k.Time:
			case k.Timestamp: switch (t.length) {
				case 0: return new i();
				case 1: return t[0].values.subarray(0, n * r);
				default: return t.reduce((e, { values: t, length: n }) => (e.array.set(t.subarray(0, n * r), e.offset), e.offset += n * r, e), {
					array: new i(n * r),
					offset: 0
				}).array;
			}
		}
		return [...this];
	}
	toString() {
		return `[${[...this].join(",")}]`;
	}
	getChild(e) {
		return this.getChildAt(this.type.children?.findIndex((t) => t.name === e));
	}
	getChildAt(t) {
		return t > -1 && t < this.numChildren ? new e(this.data.map(({ children: e }) => e[t])) : null;
	}
	get isMemoized() {
		return j.isDictionary(this.type) ? this.data[0].dictionary.isMemoized : !1;
	}
	memoize() {
		if (j.isDictionary(this.type)) {
			let t = new cp(this.data[0].dictionary), n = this.data.map((e) => {
				let n = e.clone();
				return n.dictionary = t, n;
			});
			return new e(n);
		}
		return new cp(this);
	}
	unmemoize() {
		if (j.isDictionary(this.type) && this.isMemoized) {
			let t = this.data[0].dictionary.unmemoize(), n = this.data.map((e) => {
				let n = e.clone();
				return n.dictionary = t, n;
			});
			return new e(n);
		}
		return this;
	}
};
ap = Symbol.toStringTag, U[ap] = ((e) => {
	e.type = j.prototype, e.data = [], e.length = 0, e.stride = 1, e.numChildren = 0, e._offsets = new Uint32Array([0]), e[Symbol.isConcatSpreadable] = !0;
	let t = Object.keys(k).map((e) => k[e]).filter((e) => typeof e == "number" && e !== k.NONE);
	for (let n of t) op[n] = {
		get: pd.getVisitFnByTypeId(n),
		set: yl.getVisitFnByTypeId(n),
		indexOf: np.getVisitFnByTypeId(n)
	}, sp[n] = Object.create(e, {
		isValid: { value: wf(Cf) },
		get: { value: wf(pd.getVisitFnByTypeId(n)) },
		set: { value: Tf(yl.getVisitFnByTypeId(n)) },
		indexOf: { value: Ef(np.getVisitFnByTypeId(n)) }
	});
	return "Vector";
})(U.prototype);
var cp = class e extends U {
	constructor(t) {
		super(t.data);
		let n = this.get, r = this.set, i = this.slice, a = Array(this.length);
		Object.defineProperty(this, "get", { value(e) {
			let t = a[e];
			if (t !== void 0) return t;
			let r = n.call(this, e);
			return a[e] = r, r;
		} }), Object.defineProperty(this, "set", { value(e, t) {
			r.call(this, e, t), a[e] = t;
		} }), Object.defineProperty(this, "slice", { value: (t, n) => new e(i.call(this, t, n)) }), Object.defineProperty(this, "isMemoized", { value: !0 }), Object.defineProperty(this, "unmemoize", { value: () => new U(this.data) }), Object.defineProperty(this, "memoize", { value: () => this });
	}
}, lp = class {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	offset() {
		return this.bb.readInt64(this.bb_pos);
	}
	metaDataLength() {
		return this.bb.readInt32(this.bb_pos + 8);
	}
	bodyLength() {
		return this.bb.readInt64(this.bb_pos + 16);
	}
	static sizeOf() {
		return 24;
	}
	static createBlock(e, t, n, r) {
		return e.prep(8, 24), e.writeInt64(BigInt(r ?? 0)), e.pad(4), e.writeInt32(n), e.writeInt64(BigInt(t ?? 0)), e.offset();
	}
}, up = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsFooter(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsFooter(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	version() {
		let e = this.bb.__offset(this.bb_pos, 4);
		return e ? this.bb.readInt16(this.bb_pos + e) : C.V1;
	}
	schema(e) {
		let t = this.bb.__offset(this.bb_pos, 6);
		return t ? (e || new ra()).__init(this.bb.__indirect(this.bb_pos + t), this.bb) : null;
	}
	dictionaries(e, t) {
		let n = this.bb.__offset(this.bb_pos, 8);
		return n ? (t || new lp()).__init(this.bb.__vector(this.bb_pos + n) + e * 24, this.bb) : null;
	}
	dictionariesLength() {
		let e = this.bb.__offset(this.bb_pos, 8);
		return e ? this.bb.__vector_len(this.bb_pos + e) : 0;
	}
	recordBatches(e, t) {
		let n = this.bb.__offset(this.bb_pos, 10);
		return n ? (t || new lp()).__init(this.bb.__vector(this.bb_pos + n) + e * 24, this.bb) : null;
	}
	recordBatchesLength() {
		let e = this.bb.__offset(this.bb_pos, 10);
		return e ? this.bb.__vector_len(this.bb_pos + e) : 0;
	}
	customMetadata(e, t) {
		let n = this.bb.__offset(this.bb_pos, 12);
		return n ? (t || new li()).__init(this.bb.__indirect(this.bb.__vector(this.bb_pos + n) + e * 4), this.bb) : null;
	}
	customMetadataLength() {
		let e = this.bb.__offset(this.bb_pos, 12);
		return e ? this.bb.__vector_len(this.bb_pos + e) : 0;
	}
	static startFooter(e) {
		e.startObject(5);
	}
	static addVersion(e, t) {
		e.addFieldInt16(0, t, C.V1);
	}
	static addSchema(e, t) {
		e.addFieldOffset(1, t, 0);
	}
	static addDictionaries(e, t) {
		e.addFieldOffset(2, t, 0);
	}
	static startDictionariesVector(e, t) {
		e.startVector(24, t, 8);
	}
	static addRecordBatches(e, t) {
		e.addFieldOffset(3, t, 0);
	}
	static startRecordBatchesVector(e, t) {
		e.startVector(24, t, 8);
	}
	static addCustomMetadata(e, t) {
		e.addFieldOffset(4, t, 0);
	}
	static createCustomMetadataVector(e, t) {
		e.startVector(4, t.length, 4);
		for (let n = t.length - 1; n >= 0; n--) e.addOffset(t[n]);
		return e.endVector();
	}
	static startCustomMetadataVector(e, t) {
		e.startVector(4, t, 4);
	}
	static endFooter(e) {
		return e.endObject();
	}
	static finishFooterBuffer(e, t) {
		e.finish(t);
	}
	static finishSizePrefixedFooterBuffer(e, t) {
		e.finish(t, void 0, !0);
	}
}, W = class e {
	constructor(e = [], t, n, r = C.V5) {
		this.fields = e || [], this.metadata = t || /* @__PURE__ */ new Map(), n ||= fp(this.fields), this.dictionaries = n, this.metadataVersion = r;
	}
	get [Symbol.toStringTag]() {
		return "Schema";
	}
	get names() {
		return this.fields.map((e) => e.name);
	}
	toString() {
		return `Schema<{ ${this.fields.map((e, t) => `${t}: ${e}`).join(", ")} }>`;
	}
	select(t) {
		let n = new Set(t), r = this.fields.filter((e) => n.has(e.name));
		return new e(r, this.metadata);
	}
	selectAt(t) {
		let n = t.map((e) => this.fields[e]).filter(Boolean);
		return new e(n, this.metadata);
	}
	assign(...t) {
		let n = t[0] instanceof e ? t[0] : Array.isArray(t[0]) ? new e(t[0]) : new e(t), r = [...this.fields], i = dp(dp(/* @__PURE__ */ new Map(), this.metadata), n.metadata), a = n.fields.filter((e) => {
			let t = r.findIndex((t) => t.name === e.name);
			return !~t || (r[t] = e.clone({ metadata: dp(dp(/* @__PURE__ */ new Map(), r[t].metadata), e.metadata) })) && !1;
		}), o = fp(a, /* @__PURE__ */ new Map());
		return new e([...r, ...a], i, new Map([...this.dictionaries, ...o]));
	}
};
W.prototype.fields = null, W.prototype.metadata = null, W.prototype.dictionaries = null;
var G = class e {
	static new(...t) {
		let [n, r, i, a] = t;
		return t[0] && typeof t[0] == "object" && ({name: n} = t[0], r === void 0 && (r = t[0].type), i === void 0 && (i = t[0].nullable), a === void 0 && (a = t[0].metadata)), new e(`${n}`, r, i, a);
	}
	constructor(e, t, n = !1, r) {
		this.name = e, this.type = t, this.nullable = n, this.metadata = r || /* @__PURE__ */ new Map();
	}
	get typeId() {
		return this.type.typeId;
	}
	get [Symbol.toStringTag]() {
		return "Field";
	}
	toString() {
		return `${this.name}: ${this.type}`;
	}
	clone(...t) {
		let [n, r, i, a] = t;
		return !t[0] || typeof t[0] != "object" ? [n = this.name, r = this.type, i = this.nullable, a = this.metadata] = t : {name: n = this.name, type: r = this.type, nullable: i = this.nullable, metadata: a = this.metadata} = t[0], e.new(n, r, i, a);
	}
};
G.prototype.type = null, G.prototype.name = null, G.prototype.nullable = null, G.prototype.metadata = null;
function dp(e, t) {
	return new Map([...e || /* @__PURE__ */ new Map(), ...t || /* @__PURE__ */ new Map()]);
}
function fp(e, t = /* @__PURE__ */ new Map()) {
	for (let n = -1, r = e.length; ++n < r;) {
		let r = e[n].type;
		if (j.isDictionary(r)) {
			if (!t.has(r.id)) t.set(r.id, r.dictionary);
			else if (t.get(r.id) !== r.dictionary) throw Error("Cannot create Schema containing two different dictionaries with the same Id");
		}
		r.children && r.children.length > 0 && fp(r.children, t);
	}
	return t;
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/ipc/metadata/file.mjs
var pp = wr, mp = Cr, hp = class {
	static decode(e) {
		e = new mp(S(e));
		let t = up.getRootAsFooter(e);
		return new gp(W.decode(t.schema(), /* @__PURE__ */ new Map(), t.version()), t);
	}
	static encode(e) {
		let t = new pp(), n = W.encode(t, e.schema);
		up.startRecordBatchesVector(t, e.numRecordBatches);
		for (let n of [...e.recordBatches()].slice().reverse()) _p.encode(t, n);
		let r = t.endVector();
		up.startDictionariesVector(t, e.numDictionaries);
		for (let n of [...e.dictionaryBatches()].slice().reverse()) _p.encode(t, n);
		let i = t.endVector();
		return up.startFooter(t), up.addSchema(t, n), up.addVersion(t, C.V5), up.addRecordBatches(t, r), up.addDictionaries(t, i), up.finishFooterBuffer(t, up.endFooter(t)), t.asUint8Array();
	}
	get numRecordBatches() {
		return this._recordBatches.length;
	}
	get numDictionaries() {
		return this._dictionaryBatches.length;
	}
	constructor(e, t = C.V5, n, r) {
		this.schema = e, this.version = t, n && (this._recordBatches = n), r && (this._dictionaryBatches = r);
	}
	*recordBatches() {
		for (let e, t = -1, n = this.numRecordBatches; ++t < n;) (e = this.getRecordBatch(t)) && (yield e);
	}
	*dictionaryBatches() {
		for (let e, t = -1, n = this.numDictionaries; ++t < n;) (e = this.getDictionaryBatch(t)) && (yield e);
	}
	getRecordBatch(e) {
		return e >= 0 && e < this.numRecordBatches && this._recordBatches[e] || null;
	}
	getDictionaryBatch(e) {
		return e >= 0 && e < this.numDictionaries && this._dictionaryBatches[e] || null;
	}
}, gp = class extends hp {
	get numRecordBatches() {
		return this._footer.recordBatchesLength();
	}
	get numDictionaries() {
		return this._footer.dictionariesLength();
	}
	constructor(e, t) {
		super(e, t.version()), this._footer = t;
	}
	getRecordBatch(e) {
		if (e >= 0 && e < this.numRecordBatches) {
			let t = this._footer.recordBatches(e);
			if (t) return _p.decode(t);
		}
		return null;
	}
	getDictionaryBatch(e) {
		if (e >= 0 && e < this.numDictionaries) {
			let t = this._footer.dictionaries(e);
			if (t) return _p.decode(t);
		}
		return null;
	}
}, _p = class e {
	static decode(t) {
		return new e(t.metaDataLength(), t.bodyLength(), t.offset());
	}
	static encode(e, t) {
		let { metaDataLength: n } = t, r = BigInt(t.offset), i = BigInt(t.bodyLength);
		return lp.createBlock(e, r, n, i);
	}
	constructor(e, t, n) {
		this.metaDataLength = e, this.offset = A(n), this.bodyLength = A(t);
	}
}, K = Object.freeze({
	done: !0,
	value: void 0
}), vp = class {
	constructor(e) {
		this._json = e;
	}
	get schema() {
		return this._json.schema;
	}
	get batches() {
		return this._json.batches || [];
	}
	get dictionaries() {
		return this._json.dictionaries || [];
	}
}, yp = class {
	tee() {
		return this._getDOMStream().tee();
	}
	pipe(e, t) {
		return this._getNodeStream().pipe(e, t);
	}
	pipeTo(e, t) {
		return this._getDOMStream().pipeTo(e, t);
	}
	pipeThrough(e, t) {
		return this._getDOMStream().pipeThrough(e, t);
	}
	_getDOMStream() {
		return this._DOMStream ||= this.toDOMStream();
	}
	_getNodeStream() {
		return this._nodeStream ||= this.toNodeStream();
	}
}, bp = class extends yp {
	constructor() {
		super(), this._values = [], this.resolvers = [], this._closedPromise = new Promise((e) => this._closedPromiseResolve = e);
	}
	get closed() {
		return this._closedPromise;
	}
	cancel(e) {
		return v(this, void 0, void 0, function* () {
			yield this.return(e);
		});
	}
	write(e) {
		this._ensureOpen() && (this.resolvers.length <= 0 ? this._values.push(e) : this.resolvers.shift().resolve({
			done: !1,
			value: e
		}));
	}
	abort(e) {
		this._closedPromiseResolve && (this.resolvers.length <= 0 ? this._error = { error: e } : this.resolvers.shift().reject({
			done: !0,
			value: e
		}));
	}
	close() {
		if (this._closedPromiseResolve) {
			let { resolvers: e } = this;
			for (; e.length > 0;) e.shift().resolve(K);
			this._closedPromiseResolve(), this._closedPromiseResolve = void 0;
		}
	}
	[Symbol.asyncIterator]() {
		return this;
	}
	toDOMStream(e) {
		return cr.toDOMStream(this._closedPromiseResolve || this._error ? this : this._values, e);
	}
	toNodeStream(e) {
		return cr.toNodeStream(this._closedPromiseResolve || this._error ? this : this._values, e);
	}
	throw(e) {
		return v(this, void 0, void 0, function* () {
			return yield this.abort(e), K;
		});
	}
	return(e) {
		return v(this, void 0, void 0, function* () {
			return yield this.close(), K;
		});
	}
	read(e) {
		return v(this, void 0, void 0, function* () {
			return (yield this.next(e, "read")).value;
		});
	}
	peek(e) {
		return v(this, void 0, void 0, function* () {
			return (yield this.next(e, "peek")).value;
		});
	}
	next(...e) {
		return this._values.length > 0 ? Promise.resolve({
			done: !1,
			value: this._values.shift()
		}) : this._error ? Promise.reject({
			done: !0,
			value: this._error.error
		}) : this._closedPromiseResolve ? new Promise((e, t) => {
			this.resolvers.push({
				resolve: e,
				reject: t
			});
		}) : Promise.resolve(K);
	}
	_ensureOpen() {
		if (this._closedPromiseResolve) return !0;
		throw Error("AsyncQueue is closed");
	}
}, xp = class extends bp {
	write(e) {
		if ((e = S(e)).byteLength > 0) return super.write(e);
	}
	toString(e = !1) {
		return e ? nn(this.toUint8Array(!0)) : this.toUint8Array(!1).then(nn);
	}
	toUint8Array(e = !1) {
		return e ? Tn(this._values)[0] : v(this, void 0, void 0, function* () {
			var e, t, n, r;
			let i = [], a = 0;
			try {
				for (var o = !0, s = en(this), c; c = yield s.next(), !(e = c.done); o = !0) {
					r = c.value, o = !1;
					let e = r;
					i.push(e), a += e.byteLength;
				}
			} catch (e) {
				t = { error: e };
			} finally {
				try {
					!o && !e && (n = s.return) && (yield n.call(s));
				} finally {
					if (t) throw t.error;
				}
			}
			return Tn(i, a)[0];
		});
	}
}, Sp = class {
	constructor(e) {
		e && (this.source = new wp(cr.fromIterable(e)));
	}
	[Symbol.iterator]() {
		return this;
	}
	next(e) {
		return this.source.next(e);
	}
	throw(e) {
		return this.source.throw(e);
	}
	return(e) {
		return this.source.return(e);
	}
	peek(e) {
		return this.source.peek(e);
	}
	read(e) {
		return this.source.read(e);
	}
}, Cp = class e {
	constructor(t) {
		t instanceof e ? this.source = t.source : t instanceof xp ? this.source = new Tp(cr.fromAsyncIterable(t)) : bn(t) ? this.source = new Tp(cr.fromNodeStream(t)) : vn(t) ? this.source = new Tp(cr.fromDOMStream(t)) : hn(t) ? this.source = new Tp(cr.fromDOMStream(t.body)) : un(t) ? this.source = new Tp(cr.fromIterable(t)) : (ln(t) || dn(t)) && (this.source = new Tp(cr.fromAsyncIterable(t)));
	}
	[Symbol.asyncIterator]() {
		return this;
	}
	next(e) {
		return this.source.next(e);
	}
	throw(e) {
		return this.source.throw(e);
	}
	return(e) {
		return this.source.return(e);
	}
	get closed() {
		return this.source.closed;
	}
	cancel(e) {
		return this.source.cancel(e);
	}
	peek(e) {
		return this.source.peek(e);
	}
	read(e) {
		return this.source.read(e);
	}
}, wp = class {
	constructor(e) {
		this.source = e;
	}
	cancel(e) {
		this.return(e);
	}
	peek(e) {
		return this.next(e, "peek").value;
	}
	read(e) {
		return this.next(e, "read").value;
	}
	next(e, t = "read") {
		return this.source.next({
			cmd: t,
			size: e
		});
	}
	throw(e) {
		return Object.create(this.source.throw && this.source.throw(e) || K);
	}
	return(e) {
		return Object.create(this.source.return && this.source.return(e) || K);
	}
}, Tp = class {
	constructor(e) {
		this.source = e, this._closedPromise = new Promise((e) => this._closedPromiseResolve = e);
	}
	cancel(e) {
		return v(this, void 0, void 0, function* () {
			yield this.return(e);
		});
	}
	get closed() {
		return this._closedPromise;
	}
	read(e) {
		return v(this, void 0, void 0, function* () {
			return (yield this.next(e, "read")).value;
		});
	}
	peek(e) {
		return v(this, void 0, void 0, function* () {
			return (yield this.next(e, "peek")).value;
		});
	}
	next(e) {
		return v(this, arguments, void 0, function* (e, t = "read") {
			return yield this.source.next({
				cmd: t,
				size: e
			});
		});
	}
	throw(e) {
		return v(this, void 0, void 0, function* () {
			let t = this.source.throw && (yield this.source.throw(e)) || K;
			return this._closedPromiseResolve && this._closedPromiseResolve(), this._closedPromiseResolve = void 0, Object.create(t);
		});
	}
	return(e) {
		return v(this, void 0, void 0, function* () {
			let t = this.source.return && (yield this.source.return(e)) || K;
			return this._closedPromiseResolve && this._closedPromiseResolve(), this._closedPromiseResolve = void 0, Object.create(t);
		});
	}
}, Ep = class extends Sp {
	constructor(e, t) {
		super(), this.position = 0, this.buffer = S(e), this.size = t === void 0 ? this.buffer.byteLength : t;
	}
	readInt32(e) {
		let { buffer: t, byteOffset: n } = this.readAt(e, 4);
		return new DataView(t, n).getInt32(0, !0);
	}
	seek(e) {
		return this.position = Math.min(e, this.size), e < this.size;
	}
	read(e) {
		let { buffer: t, size: n, position: r } = this;
		return t && r < n ? (typeof e != "number" && (e = 1e400), this.position = Math.min(n, r + Math.min(n - r, e)), t.subarray(r, this.position)) : null;
	}
	readAt(e, t) {
		let n = this.buffer, r = Math.min(this.size, e + t);
		return n ? n.subarray(e, r) : new Uint8Array(t);
	}
	close() {
		this.buffer &&= null;
	}
	throw(e) {
		return this.close(), {
			done: !0,
			value: e
		};
	}
	return(e) {
		return this.close(), {
			done: !0,
			value: e
		};
	}
}, em = class extends Cp {
	constructor(e, t) {
		super(), this.position = 0, this._handle = e, typeof t == "number" ? this.size = t : this._pending = v(this, void 0, void 0, function* () {
			this.size = (yield e.stat()).size, delete this._pending;
		});
	}
	readInt32(e) {
		return v(this, void 0, void 0, function* () {
			let { buffer: t, byteOffset: n } = yield this.readAt(e, 4);
			return new DataView(t, n).getInt32(0, !0);
		});
	}
	seek(e) {
		return v(this, void 0, void 0, function* () {
			return this._pending && (yield this._pending), this.position = Math.min(e, this.size), e < this.size;
		});
	}
	read(e) {
		return v(this, void 0, void 0, function* () {
			this._pending && (yield this._pending);
			let { _handle: t, size: n, position: r } = this;
			if (t && r < n) {
				typeof e != "number" && (e = 1e400);
				let i = r, a = 0, o = 0, s = Math.min(n, i + Math.min(n - i, e)), c = new Uint8Array(Math.max(0, (this.position = s) - i));
				for (; (i += o) < s && (a += o) < c.byteLength;) ({bytesRead: o} = yield t.read(c, a, c.byteLength - a, i));
				return c;
			}
			return null;
		});
	}
	readAt(e, t) {
		return v(this, void 0, void 0, function* () {
			this._pending && (yield this._pending);
			let { _handle: n, size: r } = this;
			if (n && e + t < r) {
				let i = Math.min(r, e + t), a = new Uint8Array(i - e);
				return (yield n.read(a, 0, t, e)).buffer;
			}
			return new Uint8Array(t);
		});
	}
	close() {
		return v(this, void 0, void 0, function* () {
			let e = this._handle;
			this._handle = null, e && (yield e.close());
		});
	}
	throw(e) {
		return v(this, void 0, void 0, function* () {
			return yield this.close(), {
				done: !0,
				value: e
			};
		});
	}
	return(e) {
		return v(this, void 0, void 0, function* () {
			return yield this.close(), {
				done: !0,
				value: e
			};
		});
	}
}, tm = 65536;
function nm(e) {
	return e < 0 && (e = 0xffffffff + e + 1), `0x${e.toString(16)}`;
}
var rm = 8, im = [
	1,
	10,
	100,
	1e3,
	1e4,
	1e5,
	1e6,
	1e7,
	1e8
], am = class {
	constructor(e) {
		this.buffer = e;
	}
	high() {
		return this.buffer[1];
	}
	low() {
		return this.buffer[0];
	}
	_times(e) {
		let t = new Uint32Array([
			this.buffer[1] >>> 16,
			this.buffer[1] & 65535,
			this.buffer[0] >>> 16,
			this.buffer[0] & 65535
		]), n = new Uint32Array([
			e.buffer[1] >>> 16,
			e.buffer[1] & 65535,
			e.buffer[0] >>> 16,
			e.buffer[0] & 65535
		]), r = t[3] * n[3];
		this.buffer[0] = r & 65535;
		let i = r >>> 16;
		return r = t[2] * n[3], i += r, r = t[3] * n[2] >>> 0, i += r, this.buffer[0] += i << 16, this.buffer[1] = i >>> 0 < r ? tm : 0, this.buffer[1] += i >>> 16, this.buffer[1] += t[1] * n[3] + t[2] * n[2] + t[3] * n[1], this.buffer[1] += t[0] * n[3] + t[1] * n[2] + t[2] * n[1] + t[3] * n[0] << 16, this;
	}
	_plus(e) {
		let t = this.buffer[0] + e.buffer[0] >>> 0;
		this.buffer[1] += e.buffer[1], t < this.buffer[0] >>> 0 && ++this.buffer[1], this.buffer[0] = t;
	}
	lessThan(e) {
		return this.buffer[1] < e.buffer[1] || this.buffer[1] === e.buffer[1] && this.buffer[0] < e.buffer[0];
	}
	equals(e) {
		return this.buffer[1] === e.buffer[1] && this.buffer[0] == e.buffer[0];
	}
	greaterThan(e) {
		return e.lessThan(this);
	}
	hex() {
		return `${nm(this.buffer[1])} ${nm(this.buffer[0])}`;
	}
}, q = class e extends am {
	times(e) {
		return this._times(e), this;
	}
	plus(e) {
		return this._plus(e), this;
	}
	static from(t, n = /* @__PURE__ */ new Uint32Array(2)) {
		return e.fromString(typeof t == "string" ? t : t.toString(), n);
	}
	static fromNumber(t, n = /* @__PURE__ */ new Uint32Array(2)) {
		return e.fromString(t.toString(), n);
	}
	static fromString(t, n = /* @__PURE__ */ new Uint32Array(2)) {
		let r = t.length, i = new e(n);
		for (let n = 0; n < r;) {
			let a = rm < r - n ? rm : r - n, o = new e(new Uint32Array([Number.parseInt(t.slice(n, n + a), 10), 0])), s = new e(new Uint32Array([im[a], 0]));
			i.times(s), i.plus(o), n += a;
		}
		return i;
	}
	static convertArray(t) {
		let n = new Uint32Array(t.length * 2);
		for (let r = -1, i = t.length; ++r < i;) e.from(t[r], new Uint32Array(n.buffer, n.byteOffset + 2 * r * 4, 2));
		return n;
	}
	static multiply(t, n) {
		return new e(new Uint32Array(t.buffer)).times(n);
	}
	static add(t, n) {
		return new e(new Uint32Array(t.buffer)).plus(n);
	}
}, om = class e extends am {
	negate() {
		return this.buffer[0] = ~this.buffer[0] + 1, this.buffer[1] = ~this.buffer[1], this.buffer[0] == 0 && ++this.buffer[1], this;
	}
	times(e) {
		return this._times(e), this;
	}
	plus(e) {
		return this._plus(e), this;
	}
	lessThan(e) {
		let t = this.buffer[1] | 0, n = e.buffer[1] | 0;
		return t < n || t === n && this.buffer[0] < e.buffer[0];
	}
	static from(t, n = /* @__PURE__ */ new Uint32Array(2)) {
		return e.fromString(typeof t == "string" ? t : t.toString(), n);
	}
	static fromNumber(t, n = /* @__PURE__ */ new Uint32Array(2)) {
		return e.fromString(t.toString(), n);
	}
	static fromString(t, n = /* @__PURE__ */ new Uint32Array(2)) {
		let r = t.startsWith("-"), i = t.length, a = new e(n);
		for (let n = +!!r; n < i;) {
			let r = rm < i - n ? rm : i - n, o = new e(new Uint32Array([Number.parseInt(t.slice(n, n + r), 10), 0])), s = new e(new Uint32Array([im[r], 0]));
			a.times(s), a.plus(o), n += r;
		}
		return r ? a.negate() : a;
	}
	static convertArray(t) {
		let n = new Uint32Array(t.length * 2);
		for (let r = -1, i = t.length; ++r < i;) e.from(t[r], new Uint32Array(n.buffer, n.byteOffset + 2 * r * 4, 2));
		return n;
	}
	static multiply(t, n) {
		return new e(new Uint32Array(t.buffer)).times(n);
	}
	static add(t, n) {
		return new e(new Uint32Array(t.buffer)).plus(n);
	}
}, sm = class e {
	constructor(e) {
		this.buffer = e;
	}
	high() {
		return new om(new Uint32Array(this.buffer.buffer, this.buffer.byteOffset + 8, 2));
	}
	low() {
		return new om(new Uint32Array(this.buffer.buffer, this.buffer.byteOffset, 2));
	}
	negate() {
		return this.buffer[0] = ~this.buffer[0] + 1, this.buffer[1] = ~this.buffer[1], this.buffer[2] = ~this.buffer[2], this.buffer[3] = ~this.buffer[3], this.buffer[0] == 0 && ++this.buffer[1], this.buffer[1] == 0 && ++this.buffer[2], this.buffer[2] == 0 && ++this.buffer[3], this;
	}
	times(e) {
		let t = new q(new Uint32Array([this.buffer[3], 0])), n = new q(new Uint32Array([this.buffer[2], 0])), r = new q(new Uint32Array([this.buffer[1], 0])), i = new q(new Uint32Array([this.buffer[0], 0])), a = new q(new Uint32Array([e.buffer[3], 0])), o = new q(new Uint32Array([e.buffer[2], 0])), s = new q(new Uint32Array([e.buffer[1], 0])), c = new q(new Uint32Array([e.buffer[0], 0])), l = q.multiply(i, c);
		this.buffer[0] = l.low();
		let u = new q(new Uint32Array([l.high(), 0]));
		return l = q.multiply(r, c), u.plus(l), l = q.multiply(i, s), u.plus(l), this.buffer[1] = u.low(), this.buffer[3] = +!!u.lessThan(l), this.buffer[2] = u.high(), new q(new Uint32Array(this.buffer.buffer, this.buffer.byteOffset + 8, 2)).plus(q.multiply(n, c)).plus(q.multiply(r, s)).plus(q.multiply(i, o)), this.buffer[3] += q.multiply(t, c).plus(q.multiply(n, s)).plus(q.multiply(r, o)).plus(q.multiply(i, a)).low(), this;
	}
	plus(e) {
		let t = /* @__PURE__ */ new Uint32Array(4);
		return t[3] = this.buffer[3] + e.buffer[3] >>> 0, t[2] = this.buffer[2] + e.buffer[2] >>> 0, t[1] = this.buffer[1] + e.buffer[1] >>> 0, t[0] = this.buffer[0] + e.buffer[0] >>> 0, t[0] < this.buffer[0] >>> 0 && ++t[1], t[1] < this.buffer[1] >>> 0 && ++t[2], t[2] < this.buffer[2] >>> 0 && ++t[3], this.buffer[3] = t[3], this.buffer[2] = t[2], this.buffer[1] = t[1], this.buffer[0] = t[0], this;
	}
	hex() {
		return `${nm(this.buffer[3])} ${nm(this.buffer[2])} ${nm(this.buffer[1])} ${nm(this.buffer[0])}`;
	}
	static multiply(t, n) {
		return new e(new Uint32Array(t.buffer)).times(n);
	}
	static add(t, n) {
		return new e(new Uint32Array(t.buffer)).plus(n);
	}
	static from(t, n = /* @__PURE__ */ new Uint32Array(4)) {
		return e.fromString(typeof t == "string" ? t : t.toString(), n);
	}
	static fromNumber(t, n = /* @__PURE__ */ new Uint32Array(4)) {
		return e.fromString(t.toString(), n);
	}
	static fromString(t, n = /* @__PURE__ */ new Uint32Array(4)) {
		let r = t.startsWith("-"), i = t.length, a = new e(n);
		for (let n = +!!r; n < i;) {
			let r = rm < i - n ? rm : i - n, o = new e(new Uint32Array([
				Number.parseInt(t.slice(n, n + r), 10),
				0,
				0,
				0
			])), s = new e(new Uint32Array([
				im[r],
				0,
				0,
				0
			]));
			a.times(s), a.plus(o), n += r;
		}
		return r ? a.negate() : a;
	}
	static convertArray(t) {
		let n = new Uint32Array(t.length * 4);
		for (let r = -1, i = t.length; ++r < i;) e.from(t[r], new Uint32Array(n.buffer, n.byteOffset + 16 * r, 4));
		return n;
	}
}, cm = class extends M {
	constructor(e, t, n, r, i = C.V5) {
		super(), this.nodesIndex = -1, this.buffersIndex = -1, this.bytes = e, this.nodes = t, this.buffers = n, this.dictionaries = r, this.metadataVersion = i;
	}
	visit(e) {
		return super.visit(e instanceof G ? e.type : e);
	}
	visitNull(e, { length: t } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t
		});
	}
	visitBool(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			nullBitmap: this.readNullBitmap(e, n),
			data: this.readData(e)
		});
	}
	visitInt(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			nullBitmap: this.readNullBitmap(e, n),
			data: this.readData(e)
		});
	}
	visitFloat(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			nullBitmap: this.readNullBitmap(e, n),
			data: this.readData(e)
		});
	}
	visitUtf8(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			nullBitmap: this.readNullBitmap(e, n),
			valueOffsets: this.readOffsets(e),
			data: this.readData(e)
		});
	}
	visitLargeUtf8(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			nullBitmap: this.readNullBitmap(e, n),
			valueOffsets: this.readOffsets(e),
			data: this.readData(e)
		});
	}
	visitBinary(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			nullBitmap: this.readNullBitmap(e, n),
			valueOffsets: this.readOffsets(e),
			data: this.readData(e)
		});
	}
	visitLargeBinary(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			nullBitmap: this.readNullBitmap(e, n),
			valueOffsets: this.readOffsets(e),
			data: this.readData(e)
		});
	}
	visitFixedSizeBinary(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			nullBitmap: this.readNullBitmap(e, n),
			data: this.readData(e)
		});
	}
	visitDate(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			nullBitmap: this.readNullBitmap(e, n),
			data: this.readData(e)
		});
	}
	visitTimestamp(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			nullBitmap: this.readNullBitmap(e, n),
			data: this.readData(e)
		});
	}
	visitTime(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			nullBitmap: this.readNullBitmap(e, n),
			data: this.readData(e)
		});
	}
	visitDecimal(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			nullBitmap: this.readNullBitmap(e, n),
			data: this.readData(e)
		});
	}
	visitList(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			nullBitmap: this.readNullBitmap(e, n),
			valueOffsets: this.readOffsets(e),
			child: this.visit(e.children[0])
		});
	}
	visitStruct(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			nullBitmap: this.readNullBitmap(e, n),
			children: this.visitMany(e.children)
		});
	}
	visitUnion(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return this.metadataVersion < C.V5 && this.readNullBitmap(e, n), e.mode === w.Sparse ? this.visitSparseUnion(e, {
			length: t,
			nullCount: n
		}) : this.visitDenseUnion(e, {
			length: t,
			nullCount: n
		});
	}
	visitDenseUnion(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			typeIds: this.readTypeIds(e),
			valueOffsets: this.readOffsets(e),
			children: this.visitMany(e.children)
		});
	}
	visitSparseUnion(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			typeIds: this.readTypeIds(e),
			children: this.visitMany(e.children)
		});
	}
	visitDictionary(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			nullBitmap: this.readNullBitmap(e, n),
			data: this.readData(e.indices),
			dictionary: this.readDictionary(e)
		});
	}
	visitInterval(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			nullBitmap: this.readNullBitmap(e, n),
			data: this.readData(e)
		});
	}
	visitDuration(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			nullBitmap: this.readNullBitmap(e, n),
			data: this.readData(e)
		});
	}
	visitFixedSizeList(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			nullBitmap: this.readNullBitmap(e, n),
			child: this.visit(e.children[0])
		});
	}
	visitMap(e, { length: t, nullCount: n } = this.nextFieldNode()) {
		return R({
			type: e,
			length: t,
			nullCount: n,
			nullBitmap: this.readNullBitmap(e, n),
			valueOffsets: this.readOffsets(e),
			child: this.visit(e.children[0])
		});
	}
	nextFieldNode() {
		return this.nodes[++this.nodesIndex];
	}
	nextBufferRange() {
		return this.buffers[++this.buffersIndex];
	}
	readNullBitmap(e, t, n = this.nextBufferRange()) {
		return t > 0 && this.readData(e, n) || /* @__PURE__ */ new Uint8Array();
	}
	readOffsets(e, t) {
		return this.readData(e, t);
	}
	readTypeIds(e, t) {
		return this.readData(e, t);
	}
	readData(e, { length: t, offset: n } = this.nextBufferRange()) {
		return this.bytes.subarray(n, n + t);
	}
	readDictionary(e) {
		return this.dictionaries.get(e.id);
	}
}, lm = class extends cm {
	constructor(e, t, n, r, i) {
		super(/* @__PURE__ */ new Uint8Array(), t, n, r, i), this.sources = e;
	}
	readNullBitmap(e, t, { offset: n } = this.nextBufferRange()) {
		return t <= 0 ? /* @__PURE__ */ new Uint8Array() : df(this.sources[n]);
	}
	readOffsets(e, { offset: t } = this.nextBufferRange()) {
		return x(Uint8Array, x(e.OffsetArrayType, this.sources[t]));
	}
	readTypeIds(e, { offset: t } = this.nextBufferRange()) {
		return x(Uint8Array, x(e.ArrayType, this.sources[t]));
	}
	readData(e, { offset: t } = this.nextBufferRange()) {
		let { sources: n } = this;
		return j.isTimestamp(e) || (j.isInt(e) || j.isTime(e)) && e.bitWidth === 64 || j.isDuration(e) || j.isDate(e) && e.unit === gr.MILLISECOND ? x(Uint8Array, om.convertArray(n[t])) : j.isDecimal(e) ? x(Uint8Array, sm.convertArray(n[t])) : j.isBinary(e) || j.isLargeBinary(e) || j.isFixedSizeBinary(e) ? um(n[t]) : j.isBool(e) ? df(n[t]) : j.isUtf8(e) || j.isLargeUtf8(e) ? an(n[t].join("")) : x(Uint8Array, x(e.ArrayType, n[t].map((e) => +e)));
	}
};
function um(e) {
	let t = e.join(""), n = new Uint8Array(t.length / 2);
	for (let e = 0; e < t.length; e += 2) n[e >> 1] = Number.parseInt(t.slice(e, e + 2), 16);
	return n;
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/visitor/typecomparator.mjs
var J = class extends M {
	compareSchemas(e, t) {
		return e === t || t instanceof e.constructor && this.compareManyFields(e.fields, t.fields);
	}
	compareManyFields(e, t) {
		return e === t || Array.isArray(e) && Array.isArray(t) && e.length === t.length && e.every((e, n) => this.compareFields(e, t[n]));
	}
	compareFields(e, t) {
		return e === t || t instanceof e.constructor && e.name === t.name && e.nullable === t.nullable && this.visit(e.type, t.type);
	}
};
function Y(e, t) {
	return t instanceof e.constructor;
}
function dm(e, t) {
	return e === t || Y(e, t);
}
function fm(e, t) {
	return e === t || Y(e, t) && e.bitWidth === t.bitWidth && e.isSigned === t.isSigned;
}
function pm(e, t) {
	return e === t || Y(e, t) && e.precision === t.precision;
}
function mm(e, t) {
	return e === t || Y(e, t) && e.unit === t.unit;
}
function hm(e, t) {
	return e === t || Y(e, t) && e.unit === t.unit && e.timezone === t.timezone;
}
function gm(e, t) {
	return e === t || Y(e, t) && e.unit === t.unit && e.bitWidth === t.bitWidth;
}
function _m(e, t) {
	return e === t || Y(e, t) && e.mode === t.mode && e.typeIds.every((e, n) => e === t.typeIds[n]) && bm.compareManyFields(e.children, t.children);
}
function vm(e, t) {
	return e === t || Y(e, t) && e.unit === t.unit;
}
function ym(e, t) {
	return e === t || Y(e, t) && e.unit === t.unit;
}
J.prototype.visitNull = dm, J.prototype.visitBool = dm, J.prototype.visitInt = fm, J.prototype.visitInt8 = fm, J.prototype.visitInt16 = fm, J.prototype.visitInt32 = fm, J.prototype.visitInt64 = fm, J.prototype.visitUint8 = fm, J.prototype.visitUint16 = fm, J.prototype.visitUint32 = fm, J.prototype.visitUint64 = fm, J.prototype.visitFloat = pm, J.prototype.visitFloat16 = pm, J.prototype.visitFloat32 = pm, J.prototype.visitFloat64 = pm, J.prototype.visitUtf8 = dm, J.prototype.visitLargeUtf8 = dm, J.prototype.visitBinary = dm, J.prototype.visitLargeBinary = dm, J.prototype.visitFixedSizeBinary = function(e, t) {
	return e === t || Y(e, t) && e.byteWidth === t.byteWidth;
}, J.prototype.visitDate = mm, J.prototype.visitDateDay = mm, J.prototype.visitDateMillisecond = mm, J.prototype.visitTimestamp = hm, J.prototype.visitTimestampSecond = hm, J.prototype.visitTimestampMillisecond = hm, J.prototype.visitTimestampMicrosecond = hm, J.prototype.visitTimestampNanosecond = hm, J.prototype.visitTime = gm, J.prototype.visitTimeSecond = gm, J.prototype.visitTimeMillisecond = gm, J.prototype.visitTimeMicrosecond = gm, J.prototype.visitTimeNanosecond = gm, J.prototype.visitDecimal = dm, J.prototype.visitList = function(e, t) {
	return e === t || Y(e, t) && e.children.length === t.children.length && bm.compareManyFields(e.children, t.children);
}, J.prototype.visitStruct = function(e, t) {
	return e === t || Y(e, t) && e.children.length === t.children.length && bm.compareManyFields(e.children, t.children);
}, J.prototype.visitUnion = _m, J.prototype.visitDenseUnion = _m, J.prototype.visitSparseUnion = _m, J.prototype.visitDictionary = function(e, t) {
	return e === t || Y(e, t) && e.id === t.id && e.isOrdered === t.isOrdered && bm.visit(e.indices, t.indices) && bm.visit(e.dictionary, t.dictionary);
}, J.prototype.visitInterval = vm, J.prototype.visitIntervalDayTime = vm, J.prototype.visitIntervalYearMonth = vm, J.prototype.visitDuration = ym, J.prototype.visitDurationSecond = ym, J.prototype.visitDurationMillisecond = ym, J.prototype.visitDurationMicrosecond = ym, J.prototype.visitDurationNanosecond = ym, J.prototype.visitFixedSizeList = function(e, t) {
	return e === t || Y(e, t) && e.listSize === t.listSize && e.children.length === t.children.length && bm.compareManyFields(e.children, t.children);
}, J.prototype.visitMap = function(e, t) {
	return e === t || Y(e, t) && e.keysSorted === t.keysSorted && e.children.length === t.children.length && bm.compareManyFields(e.children, t.children);
};
var bm = new J();
function xm(e, t) {
	return bm.compareSchemas(e, t);
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/util/recordbatch.mjs
function Sm(e, t) {
	return Cm(e, t.map((e) => e.data.concat()));
}
function Cm(e, t) {
	let n = [...e.fields], r = [], i = { numBatches: t.reduce((e, t) => Math.max(e, t.length), 0) }, a = 0, o = 0, s = -1, c = t.length, l, u = [];
	for (; i.numBatches-- > 0;) {
		for (o = 1e400, s = -1; ++s < c;) u[s] = l = t[s].shift(), o = Math.min(o, l ? l.length : o);
		Number.isFinite(o) && (u = wm(n, o, u, t, i), o > 0 && (r[a++] = R({
			type: new ms(n),
			length: o,
			nullCount: 0,
			children: u.slice()
		})));
	}
	return [e = e.assign(n), r.map((t) => new th(e, t))];
}
function wm(e, t, n, r, i) {
	let a = (t + 63 & -64) >> 3;
	for (let o = -1, s = r.length; ++o < s;) {
		let s = n[o], c = s?.length;
		if (c >= t) c === t ? n[o] = s : (n[o] = s.slice(0, t), i.numBatches = Math.max(i.numBatches, r[o].unshift(s.slice(t, c - t))));
		else {
			let r = e[o];
			e[o] = r.clone({ nullable: !0 }), n[o] = s?._changeLengthAndBackfillNullBitmap(t) ?? R({
				type: r.type,
				length: t,
				nullCount: t,
				nullBitmap: new Uint8Array(a)
			});
		}
	}
	return n;
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/table.mjs
var Tm, Em = class e {
	constructor(...t) {
		if (t.length === 0) return this.batches = [], this.schema = new W([]), this._offsets = [0], this;
		let n, r;
		t[0] instanceof W && (n = t.shift()), t.at(-1) instanceof Uint32Array && (r = t.pop());
		let i = (t) => {
			if (t) {
				if (t instanceof th) return [t];
				if (t instanceof e) return t.batches;
				if (t instanceof L) {
					if (t.type instanceof ms) return [new th(new W(t.type.children), t)];
				} else if (Array.isArray(t)) return t.flatMap((e) => i(e));
				else if (typeof t[Symbol.iterator] == "function") return [...t].flatMap((e) => i(e));
				else if (typeof t == "object") {
					let e = Object.keys(t), r = e.map((e) => new U([t[e]])), [, i] = Sm(n ?? new W(e.map((e, t) => new G(String(e), r[t].type, r[t].nullable))), r);
					return i.length === 0 ? [new th(t)] : i;
				}
			}
			return [];
		}, a = t.flatMap((e) => i(e));
		if (!((n = n ?? a[0]?.schema ?? new W([])) instanceof W)) throw TypeError("Table constructor expects a [Schema, RecordBatch[]] pair.");
		for (let e of a) {
			if (!(e instanceof th)) throw TypeError("Table constructor expects a [Schema, RecordBatch[]] pair.");
			if (!xm(n, e.schema)) throw TypeError("Table and inner RecordBatch schemas must be equivalent.");
		}
		this.schema = n, this.batches = a, this._offsets = r ?? bf(this.data);
	}
	get data() {
		return this.batches.map(({ data: e }) => e);
	}
	get numCols() {
		return this.schema.fields.length;
	}
	get numRows() {
		return this.data.reduce((e, t) => e + t.length, 0);
	}
	get nullCount() {
		return this._nullCount === -1 && (this._nullCount = yf(this.data)), this._nullCount;
	}
	isValid(e) {
		return !1;
	}
	get(e) {
		return null;
	}
	at(e) {
		return this.get(Cd(e, this.numRows));
	}
	set(e, t) {}
	indexOf(e, t) {
		return -1;
	}
	[Symbol.iterator]() {
		return this.batches.length > 0 ? ip.visit(new U(this.data)) : [][Symbol.iterator]();
	}
	toArray() {
		return [...this];
	}
	toString() {
		return `[
  ${this.toArray().join(",\n  ")}
]`;
	}
	concat(...t) {
		let n = this.schema, r = this.data.concat(t.flatMap(({ data: e }) => e));
		return new e(n, r.map((e) => new th(n, e)));
	}
	slice(t, n) {
		let r = this.schema;
		[t, n] = Sd({ length: this.numRows }, t, n);
		let i = xf(this.data, this._offsets, t, n);
		return new e(r, i.map((e) => new th(r, e)));
	}
	getChild(e) {
		return this.getChildAt(this.schema.fields.findIndex((t) => t.name === e));
	}
	getChildAt(e) {
		if (e > -1 && e < this.schema.fields.length) {
			let t = this.data.map((t) => t.children[e]);
			if (t.length === 0) {
				let { type: n } = this.schema.fields[e], r = R({
					type: n,
					length: 0,
					nullCount: 0
				});
				t.push(r._changeLengthAndBackfillNullBitmap(this.numRows));
			}
			return new U(t);
		}
		return null;
	}
	setChild(e, t) {
		return this.setChildAt(this.schema.fields?.findIndex((t) => t.name === e), t);
	}
	setChildAt(t, n) {
		let r = this.schema, i = [...this.batches];
		if (t > -1 && t < this.numCols) {
			n ||= new U([R({
				type: new ho(),
				length: this.numRows
			})]);
			let e = r.fields.slice(), a = e[t].clone({ type: n.type }), o = this.schema.fields.map((e, t) => this.getChildAt(t));
			[e[t], o[t]] = [a, n], [r, i] = Sm(r, o);
		}
		return new e(r, i);
	}
	select(e) {
		let t = this.schema.fields.reduce((e, t, n) => e.set(t.name, n), /* @__PURE__ */ new Map());
		return this.selectAt(e.map((e) => t.get(e)).filter((e) => e > -1));
	}
	selectAt(t) {
		let n = this.schema.selectAt(t), r = this.batches.map((e) => e.selectAt(t));
		return new e(n, r);
	}
	assign(t) {
		let n = this.schema.fields, [r, i] = t.schema.fields.reduce((e, t, r) => {
			let [i, a] = e, o = n.findIndex((e) => e.name === t.name);
			return ~o ? a[o] = r : i.push(r), e;
		}, [[], []]), a = this.schema.assign(t.schema), o = [...n.map((e, t) => [t, i[t]]).map(([e, n]) => n === void 0 ? this.getChildAt(e) : t.getChildAt(n)), ...r.map((e) => t.getChildAt(e))].filter(Boolean);
		return new e(...Sm(a, o));
	}
};
Tm = Symbol.toStringTag, Em[Tm] = ((e) => (e.schema = null, e.batches = [], e._offsets = new Uint32Array([0]), e._nullCount = -1, e[Symbol.isConcatSpreadable] = !0, e.isValid = wf(Cf), e.get = wf(pd.getVisitFn(k.Struct)), e.set = Tf(yl.getVisitFn(k.Struct)), e.indexOf = Ef(np.getVisitFn(k.Struct)), "Table"))(Em.prototype);
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/recordbatch.mjs
var eh, th = class e {
	constructor(...e) {
		switch (e.length) {
			case 2:
				if ([this.schema] = e, !(this.schema instanceof W) || ([, this.data = R({
					nullCount: 0,
					type: new ms(this.schema.fields),
					children: this.schema.fields.map((e) => R({
						type: e.type,
						nullCount: 0
					}))
				})] = e, !(this.data instanceof L))) throw TypeError("RecordBatch constructor expects a [Schema, Data] pair.");
				[this.schema, this.data] = nh(this.schema, this.data.children);
				break;
			case 1: {
				let [t] = e, { fields: n, children: r, length: i } = Object.keys(t).reduce((e, n, r) => (e.children[r] = t[n], e.length = Math.max(e.length, t[n].length), e.fields[r] = G.new({
					name: n,
					type: t[n].type,
					nullable: !0
				}), e), {
					length: 0,
					fields: [],
					children: []
				}), a = new W(n), o = R({
					type: new ms(n),
					length: i,
					children: r,
					nullCount: 0
				});
				[this.schema, this.data] = nh(a, o.children, i);
				break;
			}
			default: throw TypeError("RecordBatch constructor expects an Object mapping names to child Data, or a [Schema, Data] pair.");
		}
	}
	get dictionaries() {
		return this._dictionaries ||= rh(this.schema.fields, this.data.children);
	}
	get numCols() {
		return this.schema.fields.length;
	}
	get numRows() {
		return this.data.length;
	}
	get nullCount() {
		return this.data.nullCount;
	}
	isValid(e) {
		return this.data.getValid(e);
	}
	get(e) {
		return pd.visit(this.data, e);
	}
	at(e) {
		return this.get(Cd(e, this.numRows));
	}
	set(e, t) {
		return yl.visit(this.data, e, t);
	}
	indexOf(e, t) {
		return np.visit(this.data, e, t);
	}
	[Symbol.iterator]() {
		return ip.visit(new U([this.data]));
	}
	toArray() {
		return [...this];
	}
	concat(...e) {
		return new Em(this.schema, [this, ...e]);
	}
	slice(t, n) {
		let [r] = new U([this.data]).slice(t, n).data;
		return new e(this.schema, r);
	}
	getChild(e) {
		return this.getChildAt(this.schema.fields?.findIndex((t) => t.name === e));
	}
	getChildAt(e) {
		return e > -1 && e < this.schema.fields.length ? new U([this.data.children[e]]) : null;
	}
	setChild(e, t) {
		return this.setChildAt(this.schema.fields?.findIndex((t) => t.name === e), t);
	}
	setChildAt(t, n) {
		let r = this.schema, i = this.data;
		if (t > -1 && t < this.numCols) {
			n ||= new U([R({
				type: new ho(),
				length: this.numRows
			})]);
			let e = r.fields.slice(), a = i.children.slice(), o = e[t].clone({ type: n.type });
			[e[t], a[t]] = [o, n.data[0]], r = new W(e, new Map(this.schema.metadata)), i = R({
				type: new ms(e),
				children: a
			});
		}
		return new e(r, i);
	}
	select(t) {
		let n = this.schema.select(t), r = new ms(n.fields), i = [];
		for (let e of t) {
			let t = this.schema.fields.findIndex((t) => t.name === e);
			~t && (i[t] = this.data.children[t]);
		}
		return new e(n, R({
			type: r,
			length: this.numRows,
			children: i
		}));
	}
	selectAt(t) {
		let n = this.schema.selectAt(t), r = t.map((e) => this.data.children[e]).filter(Boolean), i = R({
			type: new ms(n.fields),
			length: this.numRows,
			children: r
		});
		return new e(n, i);
	}
};
eh = Symbol.toStringTag, th[eh] = ((e) => (e._nullCount = -1, e[Symbol.isConcatSpreadable] = !0, "RecordBatch"))(th.prototype);
function nh(e, t, n = t.reduce((e, t) => Math.max(e, t.length), 0)) {
	let r = [...e.fields], i = [...t], a = (n + 63 & -64) >> 3;
	for (let [o, s] of e.fields.entries()) {
		let e = t[o];
		e && e.length === n || (r[o] = s.clone({ nullable: !0 }), i[o] = e?._changeLengthAndBackfillNullBitmap(n) ?? R({
			type: s.type,
			length: n,
			nullCount: n,
			nullBitmap: new Uint8Array(a)
		}));
	}
	return [e.assign(r), R({
		type: new ms(r),
		length: n,
		children: i
	})];
}
function rh(e, t, n = /* @__PURE__ */ new Map()) {
	if ((e?.length ?? 0) > 0 && e?.length === t?.length) for (let r = -1, i = e.length; ++r < i;) {
		let { type: i } = e[r], a = t[r];
		for (let e of [a, ...a?.dictionary?.data || []]) rh(i.children, e?.children, n);
		if (j.isDictionary(i)) {
			let { id: e } = i;
			if (!n.has(e)) a?.dictionary && n.set(e, a.dictionary);
			else if (n.get(e) !== a.dictionary) throw Error("Cannot create Schema containing two different dictionaries with the same Id");
		}
	}
	return n;
}
var ih = class extends th {
	constructor(e) {
		let t = e.fields.map((e) => R({ type: e.type })), n = R({
			type: new ms(e.fields),
			nullCount: 0,
			children: t
		});
		super(e, n);
	}
}, ah = class e {
	constructor() {
		this.bb = null, this.bb_pos = 0;
	}
	__init(e, t) {
		return this.bb_pos = e, this.bb = t, this;
	}
	static getRootAsMessage(t, n) {
		return (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	static getSizePrefixedRootAsMessage(t, n) {
		return t.setPosition(t.position() + 4), (n || new e()).__init(t.readInt32(t.position()) + t.position(), t);
	}
	version() {
		let e = this.bb.__offset(this.bb_pos, 4);
		return e ? this.bb.readInt16(this.bb_pos + e) : C.V1;
	}
	headerType() {
		let e = this.bb.__offset(this.bb_pos, 6);
		return e ? this.bb.readUint8(this.bb_pos + e) : O.NONE;
	}
	header(e) {
		let t = this.bb.__offset(this.bb_pos, 8);
		return t ? this.bb.__union(e, this.bb_pos + t) : null;
	}
	bodyLength() {
		let e = this.bb.__offset(this.bb_pos, 10);
		return e ? this.bb.readInt64(this.bb_pos + e) : BigInt("0");
	}
	customMetadata(e, t) {
		let n = this.bb.__offset(this.bb_pos, 12);
		return n ? (t || new li()).__init(this.bb.__indirect(this.bb.__vector(this.bb_pos + n) + e * 4), this.bb) : null;
	}
	customMetadataLength() {
		let e = this.bb.__offset(this.bb_pos, 12);
		return e ? this.bb.__vector_len(this.bb_pos + e) : 0;
	}
	static startMessage(e) {
		e.startObject(5);
	}
	static addVersion(e, t) {
		e.addFieldInt16(0, t, C.V1);
	}
	static addHeaderType(e, t) {
		e.addFieldInt8(1, t, O.NONE);
	}
	static addHeader(e, t) {
		e.addFieldOffset(2, t, 0);
	}
	static addBodyLength(e, t) {
		e.addFieldInt64(3, t, BigInt("0"));
	}
	static addCustomMetadata(e, t) {
		e.addFieldOffset(4, t, 0);
	}
	static createCustomMetadataVector(e, t) {
		e.startVector(4, t.length, 4);
		for (let n = t.length - 1; n >= 0; n--) e.addOffset(t[n]);
		return e.endVector();
	}
	static startCustomMetadataVector(e, t) {
		e.startVector(4, t, 4);
	}
	static endMessage(e) {
		return e.endObject();
	}
	static finishMessageBuffer(e, t) {
		e.finish(t);
	}
	static finishSizePrefixedMessageBuffer(e, t) {
		e.finish(t, void 0, !0);
	}
	static createMessage(t, n, r, i, a, o) {
		return e.startMessage(t), e.addVersion(t, n), e.addHeaderType(t, r), e.addHeader(t, i), e.addBodyLength(t, a), e.addCustomMetadata(t, o), e.endMessage(t);
	}
}, oh = new class extends M {
	visit(e, t) {
		return e == null || t == null ? void 0 : super.visit(e, t);
	}
	visitNull(e, t) {
		return Ci.startNull(t), Ci.endNull(t);
	}
	visitInt(e, t) {
		return si.startInt(t), si.addBitWidth(t, e.bitWidth), si.addIsSigned(t, e.isSigned), si.endInt(t);
	}
	visitFloat(e, t) {
		return _i.startFloatingPoint(t), _i.addPrecision(t, e.precision), _i.endFloatingPoint(t);
	}
	visitBinary(e, t) {
		return ui.startBinary(t), ui.endBinary(t);
	}
	visitLargeBinary(e, t) {
		return yi.startLargeBinary(t), yi.endLargeBinary(t);
	}
	visitBool(e, t) {
		return di.startBool(t), di.endBool(t);
	}
	visitUtf8(e, t) {
		return ta.startUtf8(t), ta.endUtf8(t);
	}
	visitLargeUtf8(e, t) {
		return bi.startLargeUtf8(t), bi.endLargeUtf8(t);
	}
	visitDecimal(e, t) {
		return pi.startDecimal(t), pi.addScale(t, e.scale), pi.addPrecision(t, e.precision), pi.addBitWidth(t, e.bitWidth), pi.endDecimal(t);
	}
	visitDate(e, t) {
		return fi.startDate(t), fi.addUnit(t, e.unit), fi.endDate(t);
	}
	visitTime(e, t) {
		return Ti.startTime(t), Ti.addUnit(t, e.unit), Ti.addBitWidth(t, e.bitWidth), Ti.endTime(t);
	}
	visitTimestamp(e, t) {
		let n = e.timezone && t.createString(e.timezone) || void 0;
		return Ei.startTimestamp(t), Ei.addUnit(t, e.unit), n !== void 0 && Ei.addTimezone(t, n), Ei.endTimestamp(t);
	}
	visitInterval(e, t) {
		return vi.startInterval(t), vi.addUnit(t, e.unit), vi.endInterval(t);
	}
	visitDuration(e, t) {
		return mi.startDuration(t), mi.addUnit(t, e.unit), mi.endDuration(t);
	}
	visitList(e, t) {
		return xi.startList(t), xi.endList(t);
	}
	visitStruct(e, t) {
		return wi.startStruct_(t), wi.endStruct_(t);
	}
	visitUnion(e, t) {
		ea.startTypeIdsVector(t, e.typeIds.length);
		let n = ea.createTypeIdsVector(t, e.typeIds);
		return ea.startUnion(t), ea.addMode(t, e.mode), ea.addTypeIds(t, n), ea.endUnion(t);
	}
	visitDictionary(e, t) {
		let n = this.visit(e.indices, t);
		return ci.startDictionaryEncoding(t), ci.addId(t, BigInt(e.id)), ci.addIsOrdered(t, e.isOrdered), n !== void 0 && ci.addIndexType(t, n), ci.endDictionaryEncoding(t);
	}
	visitFixedSizeBinary(e, t) {
		return hi.startFixedSizeBinary(t), hi.addByteWidth(t, e.byteWidth), hi.endFixedSizeBinary(t);
	}
	visitFixedSizeList(e, t) {
		return gi.startFixedSizeList(t), gi.addListSize(t, e.listSize), gi.endFixedSizeList(t);
	}
	visitMap(e, t) {
		return Si.startMap(t), Si.addKeysSorted(t, e.keysSorted), Si.endMap(t);
	}
}();
function sh(e) {
	return new _h(e.count, lh(e.columns), uh(e.columns));
}
function ch(e, t) {
	return (e.children || []).filter(Boolean).map((e) => G.fromJSON(e, t));
}
function lh(e) {
	return (e || []).reduce((e, t) => [
		...e,
		new bh(t.count, (t.VALIDITY || []).reduce((e, t) => e + +(t === 0), 0)),
		...lh(t.children)
	], []);
}
function uh(e, t = []) {
	for (let n = -1, r = (e || []).length; ++n < r;) {
		let r = e[n];
		r.VALIDITY && t.push(new yh(t.length, r.VALIDITY.length)), r.TYPE_ID && t.push(new yh(t.length, r.TYPE_ID.length)), r.OFFSET && t.push(new yh(t.length, r.OFFSET.length)), r.DATA && t.push(new yh(t.length, r.DATA.length)), t = uh(r.children, t);
	}
	return t;
}
function dh(e = []) {
	return new Map(e.map(({ key: e, value: t }) => [e, t]));
}
function fh(e) {
	return new go(e.isSigned, e.bitWidth);
}
function ph(e, t) {
	let n = e.type.name;
	switch (n) {
		case "NONE":
		case "null": return new ho();
		case "binary": return new ns();
		case "largebinary": return new rs();
		case "utf8": return new is();
		case "largeutf8": return new as();
		case "bool": return new os();
		case "list": return new ps((t || [])[0]);
		case "struct":
		case "struct_": return new ms(t || []);
	}
	switch (n) {
		case "int": {
			let t = e.type;
			return new go(t.isSigned, t.bitWidth);
		}
		case "floatingpoint": {
			let t = e.type;
			return new To(T[t.precision]);
		}
		case "decimal": {
			let t = e.type;
			return new ss(t.scale, t.precision, t.bitWidth);
		}
		case "date": {
			let t = e.type;
			return new cs(gr[t.unit]);
		}
		case "time": {
			let t = e.type;
			return new ls(E[t.unit], t.bitWidth);
		}
		case "timestamp": {
			let t = e.type;
			return new us(E[t.unit], t.timezone);
		}
		case "interval": {
			let t = e.type;
			return new ds(_r[t.unit]);
		}
		case "duration": {
			let t = e.type;
			return new fs(E[t.unit]);
		}
		case "union": {
			let n = e.type, [r, ...i] = (n.mode + "").toLowerCase(), a = r.toUpperCase() + i.join("");
			return new hs(w[a], n.typeIds || [], t || []);
		}
		case "fixedsizebinary": return new gs(e.type.byteWidth);
		case "fixedsizelist": return new _s(e.type.listSize, (t || [])[0]);
		case "map": {
			let n = e.type;
			return new vs((t || [])[0], n.keysSorted);
		}
	}
	throw Error(`Unrecognized type: "${n}"`);
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/ipc/metadata/message.mjs
var mh = wr, hh = Cr, gh = class e {
	static fromJSON(t, n) {
		let r = new e(0, C.V5, n);
		return r._createHeader = xh(t, n), r;
	}
	static decode(t) {
		t = new hh(S(t));
		let n = ah.getRootAsMessage(t), r = n.bodyLength(), i = n.version(), a = n.headerType(), o = new e(r, i, a);
		return o._createHeader = Sh(n, a), o;
	}
	static encode(e) {
		let t = new mh(), n = -1;
		return e.isSchema() ? n = W.encode(t, e.header()) : e.isRecordBatch() ? n = _h.encode(t, e.header()) : e.isDictionaryBatch() && (n = vh.encode(t, e.header())), ah.startMessage(t), ah.addVersion(t, C.V5), ah.addHeader(t, n), ah.addHeaderType(t, e.headerType), ah.addBodyLength(t, BigInt(e.bodyLength)), ah.finishMessageBuffer(t, ah.endMessage(t)), t.asUint8Array();
	}
	static from(t, n = 0) {
		if (t instanceof W) return new e(0, C.V5, O.Schema, t);
		if (t instanceof _h) return new e(n, C.V5, O.RecordBatch, t);
		if (t instanceof vh) return new e(n, C.V5, O.DictionaryBatch, t);
		throw Error(`Unrecognized Message header: ${t}`);
	}
	get type() {
		return this.headerType;
	}
	get version() {
		return this._version;
	}
	get headerType() {
		return this._headerType;
	}
	get bodyLength() {
		return this._bodyLength;
	}
	header() {
		return this._createHeader();
	}
	isSchema() {
		return this.headerType === O.Schema;
	}
	isRecordBatch() {
		return this.headerType === O.RecordBatch;
	}
	isDictionaryBatch() {
		return this.headerType === O.DictionaryBatch;
	}
	constructor(e, t, n, r) {
		this._version = t, this._headerType = n, this.body = /* @__PURE__ */ new Uint8Array(), r && (this._createHeader = () => r), this._bodyLength = A(e);
	}
}, _h = class {
	get nodes() {
		return this._nodes;
	}
	get length() {
		return this._length;
	}
	get buffers() {
		return this._buffers;
	}
	constructor(e, t, n) {
		this._nodes = t, this._buffers = n, this._length = A(e);
	}
}, vh = class {
	get id() {
		return this._id;
	}
	get data() {
		return this._data;
	}
	get isDelta() {
		return this._isDelta;
	}
	get length() {
		return this.data.length;
	}
	get nodes() {
		return this.data.nodes;
	}
	get buffers() {
		return this.data.buffers;
	}
	constructor(e, t, n = !1) {
		this._data = e, this._isDelta = n, this._id = A(t);
	}
}, yh = class {
	constructor(e, t) {
		this.offset = A(e), this.length = A(t);
	}
}, bh = class {
	constructor(e, t) {
		this.length = A(e), this.nullCount = A(t);
	}
};
function xh(e, t) {
	return (() => {
		switch (t) {
			case O.Schema: return W.fromJSON(e);
			case O.RecordBatch: return _h.fromJSON(e);
			case O.DictionaryBatch: return vh.fromJSON(e);
		}
		throw Error(`Unrecognized Message type: { name: ${O[t]}, type: ${t} }`);
	});
}
function Sh(e, t) {
	return (() => {
		switch (t) {
			case O.Schema: return W.decode(e.header(new ra()), /* @__PURE__ */ new Map(), e.version());
			case O.RecordBatch: return _h.decode(e.header(new ri()), e.version());
			case O.DictionaryBatch: return vh.decode(e.header(new ii()), e.version());
		}
		throw Error(`Unrecognized Message type: { name: ${O[t]}, type: ${t} }`);
	});
}
G.encode = function(e, t) {
	let n = -1, r = -1, i = -1, a = t.type, o = t.typeId;
	j.isDictionary(a) ? (o = a.dictionary.typeId, i = oh.visit(a, e), r = oh.visit(a.dictionary, e)) : r = oh.visit(a, e);
	let s = (a.children || []).map((t) => G.encode(e, t)), c = na.createChildrenVector(e, s), l = t.metadata && t.metadata.size > 0 ? na.createCustomMetadataVector(e, [...t.metadata].map(([t, n]) => {
		let r = e.createString(`${t}`), i = e.createString(`${n}`);
		return li.startKeyValue(e), li.addKey(e, r), li.addValue(e, i), li.endKeyValue(e);
	})) : -1;
	return t.name && (n = e.createString(t.name)), na.startField(e), na.addType(e, r), na.addTypeType(e, o), na.addChildren(e, c), na.addNullable(e, !!t.nullable), n !== -1 && na.addName(e, n), i !== -1 && na.addDictionary(e, i), l !== -1 && na.addCustomMetadata(e, l), na.endField(e);
}, G.decode = function(e, t) {
	let n, r, i, a, o, s;
	return !t || !(s = e.dictionary()) ? (i = ng(e, Eh(e, t)), r = new G(e.name(), i, e.nullable(), eg(e))) : t.has(n = A(s.id())) ? (a = (a = s.indexType()) ? tg(a) : new yo(), o = new bs(t.get(n), a, n, s.isOrdered()), r = new G(e.name(), o, e.nullable(), eg(e))) : (a = (a = s.indexType()) ? tg(a) : new yo(), t.set(n, i = ng(e, Eh(e, t))), o = new bs(i, a, n, s.isOrdered()), r = new G(e.name(), o, e.nullable(), eg(e))), r || null;
}, G.fromJSON = function(e, t) {
	let n, r, i, a, o, s;
	return !t || !(a = e.dictionary) ? (o = ph(e, ch(e, t)), i = new G(e.name, o, e.nullable, dh(e.metadata))) : t.has(n = a.id) ? (r = (r = a.indexType) ? fh(r) : new yo(), s = new bs(t.get(n), r, n, a.isOrdered), i = new G(e.name, s, e.nullable, dh(e.metadata))) : (r = (r = a.indexType) ? fh(r) : new yo(), t.set(n, o = ph(e, ch(e, t))), s = new bs(o, r, n, a.isOrdered), i = new G(e.name, s, e.nullable, dh(e.metadata))), i || null;
}, W.encode = function(e, t) {
	let n = t.fields.map((t) => G.encode(e, t));
	ra.startFieldsVector(e, n.length);
	let r = ra.createFieldsVector(e, n), i = t.metadata && t.metadata.size > 0 ? ra.createCustomMetadataVector(e, [...t.metadata].map(([t, n]) => {
		let r = e.createString(`${t}`), i = e.createString(`${n}`);
		return li.startKeyValue(e), li.addKey(e, r), li.addValue(e, i), li.endKeyValue(e);
	})) : -1;
	return ra.startSchema(e), ra.addFields(e, r), ra.addEndianness(e, rg ? ai.Little : ai.Big), i !== -1 && ra.addCustomMetadata(e, i), ra.endSchema(e);
}, W.decode = function(e, t = /* @__PURE__ */ new Map(), n = C.V5) {
	return new W(Th(e, t), eg(e), t, n);
}, W.fromJSON = function(e, t = /* @__PURE__ */ new Map()) {
	return new W(function(e, t) {
		return (e.fields || []).filter(Boolean).map((e) => G.fromJSON(e, t));
	}(e, t), dh(e.metadata), t);
}, _h.encode = function(e, t) {
	let n = t.nodes || [], r = t.buffers || [];
	ri.startNodesVector(e, n.length);
	for (let t of n.slice().reverse()) bh.encode(e, t);
	let i = e.endVector();
	ri.startBuffersVector(e, r.length);
	for (let t of r.slice().reverse()) yh.encode(e, t);
	let a = e.endVector();
	return ri.startRecordBatch(e), ri.addLength(e, BigInt(t.length)), ri.addNodes(e, i), ri.addBuffers(e, a), ri.endRecordBatch(e);
}, _h.decode = function(e, t = C.V5) {
	if (e.compression() !== null) throw Error("Record batch compression not implemented");
	return new _h(e.length(), Ch(e), wh(e, t));
}, _h.fromJSON = sh, vh.encode = function(e, t) {
	let n = _h.encode(e, t.data);
	return ii.startDictionaryBatch(e), ii.addId(e, BigInt(t.id)), ii.addIsDelta(e, t.isDelta), ii.addData(e, n), ii.endDictionaryBatch(e);
}, vh.decode = function(e, t = C.V5) {
	return new vh(_h.decode(e.data(), t), e.id(), e.isDelta());
}, vh.fromJSON = function(e) {
	return new vh(sh(e.data), e.id, e.isDelta);
}, bh.encode = function(e, t) {
	return ni.createFieldNode(e, BigInt(t.length), BigInt(t.nullCount));
}, bh.decode = function(e) {
	return new bh(e.length(), e.nullCount());
}, yh.encode = function(e, t) {
	return ti.createBuffer(e, BigInt(t.offset), BigInt(t.length));
}, yh.decode = function(e) {
	return new yh(e.offset(), e.length());
};
function Ch(e) {
	let t = [];
	for (let n, r = -1, i = -1, a = e.nodesLength(); ++r < a;) (n = e.nodes(r)) && (t[++i] = bh.decode(n));
	return t;
}
function wh(e, t) {
	let n = [];
	for (let r, i = -1, a = -1, o = e.buffersLength(); ++i < o;) (r = e.buffers(i)) && (t < C.V4 && (r.bb_pos += 8 * (i + 1)), n[++a] = yh.decode(r));
	return n;
}
function Th(e, t) {
	let n = [];
	for (let r, i = -1, a = -1, o = e.fieldsLength(); ++i < o;) (r = e.fields(i)) && (n[++a] = G.decode(r, t));
	return n;
}
function Eh(e, t) {
	let n = [];
	for (let r, i = -1, a = -1, o = e.childrenLength(); ++i < o;) (r = e.children(i)) && (n[++a] = G.decode(r, t));
	return n;
}
function eg(e) {
	let t = /* @__PURE__ */ new Map();
	if (e) for (let n, r, i = -1, a = Math.trunc(e.customMetadataLength()); ++i < a;) (n = e.customMetadata(i)) && (r = n.key()) != null && t.set(r, n.value());
	return t;
}
function tg(e) {
	return new go(e.isSigned(), e.bitWidth());
}
function ng(e, t) {
	let n = e.typeType();
	switch (n) {
		case D.NONE:
		case D.Null: return new ho();
		case D.Binary: return new ns();
		case D.LargeBinary: return new rs();
		case D.Utf8: return new is();
		case D.LargeUtf8: return new as();
		case D.Bool: return new os();
		case D.List: return new ps((t || [])[0]);
		case D.Struct_: return new ms(t || []);
	}
	switch (n) {
		case D.Int: {
			let t = e.type(new si());
			return new go(t.isSigned(), t.bitWidth());
		}
		case D.FloatingPoint: return new To(e.type(new _i()).precision());
		case D.Decimal: {
			let t = e.type(new pi());
			return new ss(t.scale(), t.precision(), t.bitWidth());
		}
		case D.Date: return new cs(e.type(new fi()).unit());
		case D.Time: {
			let t = e.type(new Ti());
			return new ls(t.unit(), t.bitWidth());
		}
		case D.Timestamp: {
			let t = e.type(new Ei());
			return new us(t.unit(), t.timezone());
		}
		case D.Interval: return new ds(e.type(new vi()).unit());
		case D.Duration: return new fs(e.type(new mi()).unit());
		case D.Union: {
			let n = e.type(new ea());
			return new hs(n.mode(), n.typeIdsArray() || [], t || []);
		}
		case D.FixedSizeBinary: return new gs(e.type(new hi()).byteWidth());
		case D.FixedSizeList: return new _s(e.type(new gi()).listSize(), (t || [])[0]);
		case D.Map: {
			let n = e.type(new Si());
			return new vs((t || [])[0], n.keysSorted());
		}
	}
	throw Error(`Unrecognized type: "${D[n]}" (${n})`);
}
var rg = (() => {
	let e = /* @__PURE__ */ new ArrayBuffer(2);
	return new DataView(e).setInt16(0, 256, !0), new Int16Array(e)[0] === 256;
})(), ig = (e) => `Expected ${O[e]} Message in stream, but was null or length 0.`, ag = (e) => `Header pointer of flatbuffer-encoded ${O[e]} Message is null or length 0.`, og = (e, t) => `Expected to read ${e} metadata bytes, but only read ${t}.`, sg = (e, t) => `Expected to read ${e} bytes for message body, but only read ${t}.`, cg = class {
	constructor(e) {
		this.source = e instanceof Sp ? e : new Sp(e);
	}
	[Symbol.iterator]() {
		return this;
	}
	next() {
		let e;
		return (e = this.readMetadataLength()).done || e.value === -1 && (e = this.readMetadataLength()).done || (e = this.readMetadata(e.value)).done ? K : e;
	}
	throw(e) {
		return this.source.throw(e);
	}
	return(e) {
		return this.source.return(e);
	}
	readMessage(e) {
		let t;
		if ((t = this.next()).done) return null;
		if (e != null && t.value.headerType !== e) throw Error(ig(e));
		return t.value;
	}
	readMessageBody(e) {
		if (e <= 0) return /* @__PURE__ */ new Uint8Array();
		let t = S(this.source.read(e));
		if (t.byteLength < e) throw Error(sg(e, t.byteLength));
		return t.byteOffset % 8 == 0 && t.byteOffset + t.byteLength <= t.buffer.byteLength ? t : t.slice();
	}
	readSchema(e = !1) {
		let t = O.Schema, n = this.readMessage(t)?.header();
		if (e && !n) throw Error(ag(t));
		return n;
	}
	readMetadataLength() {
		let e = this.source.read(4), t = (e && new Cr(e))?.readInt32(0) || 0;
		return {
			done: t === 0,
			value: t
		};
	}
	readMetadata(e) {
		let t = this.source.read(e);
		if (!t) return K;
		if (t.byteLength < e) throw Error(og(e, t.byteLength));
		return {
			done: !1,
			value: gh.decode(t)
		};
	}
}, lg = class {
	constructor(e, t) {
		this.source = e instanceof Cp ? e : mn(e) ? new em(e, t) : new Cp(e);
	}
	[Symbol.asyncIterator]() {
		return this;
	}
	next() {
		return v(this, void 0, void 0, function* () {
			let e;
			return (e = yield this.readMetadataLength()).done || e.value === -1 && (e = yield this.readMetadataLength()).done || (e = yield this.readMetadata(e.value)).done ? K : e;
		});
	}
	throw(e) {
		return v(this, void 0, void 0, function* () {
			return yield this.source.throw(e);
		});
	}
	return(e) {
		return v(this, void 0, void 0, function* () {
			return yield this.source.return(e);
		});
	}
	readMessage(e) {
		return v(this, void 0, void 0, function* () {
			let t;
			if ((t = yield this.next()).done) return null;
			if (e != null && t.value.headerType !== e) throw Error(ig(e));
			return t.value;
		});
	}
	readMessageBody(e) {
		return v(this, void 0, void 0, function* () {
			if (e <= 0) return /* @__PURE__ */ new Uint8Array();
			let t = S(yield this.source.read(e));
			if (t.byteLength < e) throw Error(sg(e, t.byteLength));
			return t.byteOffset % 8 == 0 && t.byteOffset + t.byteLength <= t.buffer.byteLength ? t : t.slice();
		});
	}
	readSchema() {
		return v(this, arguments, void 0, function* (e = !1) {
			let t = O.Schema, n = (yield this.readMessage(t))?.header();
			if (e && !n) throw Error(ag(t));
			return n;
		});
	}
	readMetadataLength() {
		return v(this, void 0, void 0, function* () {
			let e = yield this.source.read(4), t = (e && new Cr(e))?.readInt32(0) || 0;
			return {
				done: t === 0,
				value: t
			};
		});
	}
	readMetadata(e) {
		return v(this, void 0, void 0, function* () {
			let t = yield this.source.read(e);
			if (!t) return K;
			if (t.byteLength < e) throw Error(og(e, t.byteLength));
			return {
				done: !1,
				value: gh.decode(t)
			};
		});
	}
}, ug = class extends cg {
	constructor(e) {
		super(/* @__PURE__ */ new Uint8Array()), this._schema = !1, this._body = [], this._batchIndex = 0, this._dictionaryIndex = 0, this._json = e instanceof vp ? e : new vp(e);
	}
	next() {
		let { _json: e } = this;
		if (!this._schema) return this._schema = !0, {
			done: !1,
			value: gh.fromJSON(e.schema, O.Schema)
		};
		if (this._dictionaryIndex < e.dictionaries.length) {
			let t = e.dictionaries[this._dictionaryIndex++];
			return this._body = t.data.columns, {
				done: !1,
				value: gh.fromJSON(t, O.DictionaryBatch)
			};
		}
		if (this._batchIndex < e.batches.length) {
			let t = e.batches[this._batchIndex++];
			return this._body = t.columns, {
				done: !1,
				value: gh.fromJSON(t, O.RecordBatch)
			};
		}
		return this._body = [], K;
	}
	readMessageBody(e) {
		return t(this._body);
		function t(e) {
			return (e || []).reduce((e, n) => [
				...e,
				...n.VALIDITY && [n.VALIDITY] || [],
				...n.TYPE_ID && [n.TYPE_ID] || [],
				...n.OFFSET && [n.OFFSET] || [],
				...n.DATA && [n.DATA] || [],
				...t(n.children)
			], []);
		}
	}
	readMessage(e) {
		let t;
		if ((t = this.next()).done) return null;
		if (e != null && t.value.headerType !== e) throw Error(ig(e));
		return t.value;
	}
	readSchema() {
		let e = O.Schema, t = this.readMessage(e), n = t?.header();
		if (!t || !n) throw Error(ag(e));
		return n;
	}
}, dg = /* @__PURE__ */ new Uint8Array(6);
for (let e = 0; e < 6; e += 1) dg[e] = "ARROW1".codePointAt(e);
function fg(e, t = 0) {
	for (let n = -1, r = dg.length; ++n < r;) if (dg[n] !== e[t + n]) return !1;
	return !0;
}
var pg = dg.length, mg = pg + 4, hg = pg * 2 + 4, gg = class e extends yp {
	constructor(e) {
		super(), this._impl = e;
	}
	get closed() {
		return this._impl.closed;
	}
	get schema() {
		return this._impl.schema;
	}
	get autoDestroy() {
		return this._impl.autoDestroy;
	}
	get dictionaries() {
		return this._impl.dictionaries;
	}
	get numDictionaries() {
		return this._impl.numDictionaries;
	}
	get numRecordBatches() {
		return this._impl.numRecordBatches;
	}
	get footer() {
		return this._impl.isFile() ? this._impl.footer : null;
	}
	isSync() {
		return this._impl.isSync();
	}
	isAsync() {
		return this._impl.isAsync();
	}
	isFile() {
		return this._impl.isFile();
	}
	isStream() {
		return this._impl.isStream();
	}
	next() {
		return this._impl.next();
	}
	throw(e) {
		return this._impl.throw(e);
	}
	return(e) {
		return this._impl.return(e);
	}
	cancel() {
		return this._impl.cancel();
	}
	reset(e) {
		return this._impl.reset(e), this._DOMStream = void 0, this._nodeStream = void 0, this;
	}
	open(e) {
		let t = this._impl.open(e);
		return ln(t) ? t.then(() => this) : this;
	}
	readRecordBatch(e) {
		return this._impl.isFile() ? this._impl.readRecordBatch(e) : null;
	}
	[Symbol.iterator]() {
		return this._impl[Symbol.iterator]();
	}
	[Symbol.asyncIterator]() {
		return this._impl[Symbol.asyncIterator]();
	}
	toDOMStream() {
		return cr.toDOMStream(this.isSync() ? { [Symbol.iterator]: () => this } : { [Symbol.asyncIterator]: () => this });
	}
	toNodeStream() {
		return cr.toNodeStream(this.isSync() ? { [Symbol.iterator]: () => this } : { [Symbol.asyncIterator]: () => this }, { objectMode: !0 });
	}
	static throughNode(e) {
		throw Error("\"throughNode\" not available in this environment");
	}
	static throughDOM(e, t) {
		throw Error("\"throughDOM\" not available in this environment");
	}
	static from(t) {
		return t instanceof e ? t : fn(t) ? r_(t) : mn(t) ? o_(t) : ln(t) ? v(this, void 0, void 0, function* () {
			return yield e.from(yield t);
		}) : hn(t) || vn(t) || bn(t) || dn(t) ? a_(new Cp(t)) : i_(new Sp(t));
	}
	static readAll(t) {
		return t instanceof e ? t.isSync() ? t_(t) : n_(t) : fn(t) || ArrayBuffer.isView(t) || un(t) || pn(t) ? t_(t) : n_(t);
	}
}, _g = class extends gg {
	constructor(e) {
		super(e), this._impl = e;
	}
	readAll() {
		return [...this];
	}
	[Symbol.iterator]() {
		return this._impl[Symbol.iterator]();
	}
	[Symbol.asyncIterator]() {
		return Tt(this, arguments, function* () {
			yield y(yield* Et(en(this[Symbol.iterator]())));
		});
	}
}, vg = class extends gg {
	constructor(e) {
		super(e), this._impl = e;
	}
	readAll() {
		return v(this, void 0, void 0, function* () {
			var e, t, n, r;
			let i = [];
			try {
				for (var a = !0, o = en(this), s; s = yield o.next(), !(e = s.done); a = !0) {
					r = s.value, a = !1;
					let e = r;
					i.push(e);
				}
			} catch (e) {
				t = { error: e };
			} finally {
				try {
					!a && !e && (n = o.return) && (yield n.call(o));
				} finally {
					if (t) throw t.error;
				}
			}
			return i;
		});
	}
	[Symbol.iterator]() {
		throw Error("AsyncRecordBatchStreamReader is not Iterable");
	}
	[Symbol.asyncIterator]() {
		return this._impl[Symbol.asyncIterator]();
	}
}, yg = class extends _g {
	constructor(e) {
		super(e), this._impl = e;
	}
}, bg = class extends vg {
	constructor(e) {
		super(e), this._impl = e;
	}
}, xg = class {
	get numDictionaries() {
		return this._dictionaryIndex;
	}
	get numRecordBatches() {
		return this._recordBatchIndex;
	}
	constructor(e = /* @__PURE__ */ new Map()) {
		this.closed = !1, this.autoDestroy = !0, this._dictionaryIndex = 0, this._recordBatchIndex = 0, this.dictionaries = e;
	}
	isSync() {
		return !1;
	}
	isAsync() {
		return !1;
	}
	isFile() {
		return !1;
	}
	isStream() {
		return !1;
	}
	reset(e) {
		return this._dictionaryIndex = 0, this._recordBatchIndex = 0, this.schema = e, this.dictionaries = /* @__PURE__ */ new Map(), this;
	}
	_loadRecordBatch(e, t) {
		let n = this._loadVectors(e, t, this.schema.fields), r = R({
			type: new ms(this.schema.fields),
			length: e.length,
			children: n
		});
		return new th(this.schema, r);
	}
	_loadDictionaryBatch(e, t) {
		let { id: n, isDelta: r } = e, { dictionaries: i, schema: a } = this, o = i.get(n), s = a.dictionaries.get(n), c = this._loadVectors(e.data, t, [s]);
		return (o && r ? o.concat(new U(c)) : new U(c)).memoize();
	}
	_loadVectors(e, t, n) {
		return new cm(t, e.nodes, e.buffers, this.dictionaries, this.schema.metadataVersion).visitMany(n);
	}
}, Sg = class extends xg {
	constructor(e, t) {
		super(t), this._reader = fn(e) ? new ug(this._handle = e) : new cg(this._handle = e);
	}
	isSync() {
		return !0;
	}
	isStream() {
		return !0;
	}
	[Symbol.iterator]() {
		return this;
	}
	cancel() {
		!this.closed && (this.closed = !0) && (this.reset()._reader.return(), this._reader = null, this.dictionaries = null);
	}
	open(e) {
		return this.closed || (this.autoDestroy = e_(this, e), this.schema ||= this._reader.readSchema()) || this.cancel(), this;
	}
	throw(e) {
		return !this.closed && this.autoDestroy && (this.closed = !0) ? this.reset()._reader.throw(e) : K;
	}
	return(e) {
		return !this.closed && this.autoDestroy && (this.closed = !0) ? this.reset()._reader.return(e) : K;
	}
	next() {
		if (this.closed) return K;
		let e, { _reader: t } = this;
		for (; e = this._readNextMessageAndValidate();) if (e.isSchema()) this.reset(e.header());
		else if (e.isRecordBatch()) {
			this._recordBatchIndex++;
			let n = e.header(), r = t.readMessageBody(e.bodyLength);
			return {
				done: !1,
				value: this._loadRecordBatch(n, r)
			};
		} else if (e.isDictionaryBatch()) {
			this._dictionaryIndex++;
			let n = e.header(), r = t.readMessageBody(e.bodyLength), i = this._loadDictionaryBatch(n, r);
			this.dictionaries.set(n.id, i);
		}
		return this.schema && this._recordBatchIndex === 0 ? (this._recordBatchIndex++, {
			done: !1,
			value: new ih(this.schema)
		}) : this.return();
	}
	_readNextMessageAndValidate(e) {
		return this._reader.readMessage(e);
	}
}, Cg = class extends xg {
	constructor(e, t) {
		super(t), this._reader = new lg(this._handle = e);
	}
	isAsync() {
		return !0;
	}
	isStream() {
		return !0;
	}
	[Symbol.asyncIterator]() {
		return this;
	}
	cancel() {
		return v(this, void 0, void 0, function* () {
			!this.closed && (this.closed = !0) && (yield this.reset()._reader.return(), this._reader = null, this.dictionaries = null);
		});
	}
	open(e) {
		return v(this, void 0, void 0, function* () {
			return this.closed || (this.autoDestroy = e_(this, e), this.schema ||= yield this._reader.readSchema()) || (yield this.cancel()), this;
		});
	}
	throw(e) {
		return v(this, void 0, void 0, function* () {
			return !this.closed && this.autoDestroy && (this.closed = !0) ? yield this.reset()._reader.throw(e) : K;
		});
	}
	return(e) {
		return v(this, void 0, void 0, function* () {
			return !this.closed && this.autoDestroy && (this.closed = !0) ? yield this.reset()._reader.return(e) : K;
		});
	}
	next() {
		return v(this, void 0, void 0, function* () {
			if (this.closed) return K;
			let e, { _reader: t } = this;
			for (; e = yield this._readNextMessageAndValidate();) if (e.isSchema()) yield this.reset(e.header());
			else if (e.isRecordBatch()) {
				this._recordBatchIndex++;
				let n = e.header(), r = yield t.readMessageBody(e.bodyLength);
				return {
					done: !1,
					value: this._loadRecordBatch(n, r)
				};
			} else if (e.isDictionaryBatch()) {
				this._dictionaryIndex++;
				let n = e.header(), r = yield t.readMessageBody(e.bodyLength), i = this._loadDictionaryBatch(n, r);
				this.dictionaries.set(n.id, i);
			}
			return this.schema && this._recordBatchIndex === 0 ? (this._recordBatchIndex++, {
				done: !1,
				value: new ih(this.schema)
			}) : yield this.return();
		});
	}
	_readNextMessageAndValidate(e) {
		return v(this, void 0, void 0, function* () {
			return yield this._reader.readMessage(e);
		});
	}
}, wg = class extends Sg {
	get footer() {
		return this._footer;
	}
	get numDictionaries() {
		return this._footer ? this._footer.numDictionaries : 0;
	}
	get numRecordBatches() {
		return this._footer ? this._footer.numRecordBatches : 0;
	}
	constructor(e, t) {
		super(e instanceof Ep ? e : new Ep(e), t);
	}
	isSync() {
		return !0;
	}
	isFile() {
		return !0;
	}
	open(e) {
		if (!this.closed && !this._footer) {
			this.schema = (this._footer = this._readFooter()).schema;
			for (let e of this._footer.dictionaryBatches()) e && this._readDictionaryBatch(this._dictionaryIndex++);
		}
		return super.open(e);
	}
	readRecordBatch(e) {
		if (this.closed) return null;
		this._footer || this.open();
		let t = this._footer?.getRecordBatch(e);
		if (t && this._handle.seek(t.offset)) {
			let e = this._reader.readMessage(O.RecordBatch);
			if (e?.isRecordBatch()) {
				let t = e.header(), n = this._reader.readMessageBody(e.bodyLength);
				return this._loadRecordBatch(t, n);
			}
		}
		return null;
	}
	_readDictionaryBatch(e) {
		let t = this._footer?.getDictionaryBatch(e);
		if (t && this._handle.seek(t.offset)) {
			let e = this._reader.readMessage(O.DictionaryBatch);
			if (e?.isDictionaryBatch()) {
				let t = e.header(), n = this._reader.readMessageBody(e.bodyLength), r = this._loadDictionaryBatch(t, n);
				this.dictionaries.set(t.id, r);
			}
		}
	}
	_readFooter() {
		let { _handle: e } = this, t = e.size - mg, n = e.readInt32(t), r = e.readAt(t - n, n);
		return hp.decode(r);
	}
	_readNextMessageAndValidate(e) {
		if (this._footer || this.open(), this._footer && this._recordBatchIndex < this.numRecordBatches) {
			let t = this._footer?.getRecordBatch(this._recordBatchIndex);
			if (t && this._handle.seek(t.offset)) return this._reader.readMessage(e);
		}
		return null;
	}
}, Tg = class extends Cg {
	get footer() {
		return this._footer;
	}
	get numDictionaries() {
		return this._footer ? this._footer.numDictionaries : 0;
	}
	get numRecordBatches() {
		return this._footer ? this._footer.numRecordBatches : 0;
	}
	constructor(e, ...t) {
		let n = typeof t[0] == "number" ? void 0 : t.shift(), r = t[0] instanceof Map ? t.shift() : void 0;
		super(e instanceof em ? e : new em(e, n), r);
	}
	isFile() {
		return !0;
	}
	isAsync() {
		return !0;
	}
	open(e) {
		let t = Object.create(null, { open: { get: () => super.open } });
		return v(this, void 0, void 0, function* () {
			if (!this.closed && !this._footer) {
				this.schema = (this._footer = yield this._readFooter()).schema;
				for (let e of this._footer.dictionaryBatches()) e && (yield this._readDictionaryBatch(this._dictionaryIndex++));
			}
			return yield t.open.call(this, e);
		});
	}
	readRecordBatch(e) {
		return v(this, void 0, void 0, function* () {
			if (this.closed) return null;
			this._footer || (yield this.open());
			let t = this._footer?.getRecordBatch(e);
			if (t && (yield this._handle.seek(t.offset))) {
				let e = yield this._reader.readMessage(O.RecordBatch);
				if (e?.isRecordBatch()) {
					let t = e.header(), n = yield this._reader.readMessageBody(e.bodyLength);
					return this._loadRecordBatch(t, n);
				}
			}
			return null;
		});
	}
	_readDictionaryBatch(e) {
		return v(this, void 0, void 0, function* () {
			let t = this._footer?.getDictionaryBatch(e);
			if (t && (yield this._handle.seek(t.offset))) {
				let e = yield this._reader.readMessage(O.DictionaryBatch);
				if (e?.isDictionaryBatch()) {
					let t = e.header(), n = yield this._reader.readMessageBody(e.bodyLength), r = this._loadDictionaryBatch(t, n);
					this.dictionaries.set(t.id, r);
				}
			}
		});
	}
	_readFooter() {
		return v(this, void 0, void 0, function* () {
			let { _handle: e } = this;
			e._pending && (yield e._pending);
			let t = e.size - mg, n = yield e.readInt32(t), r = yield e.readAt(t - n, n);
			return hp.decode(r);
		});
	}
	_readNextMessageAndValidate(e) {
		return v(this, void 0, void 0, function* () {
			if (this._footer || (yield this.open()), this._footer && this._recordBatchIndex < this.numRecordBatches) {
				let t = this._footer.getRecordBatch(this._recordBatchIndex);
				if (t && (yield this._handle.seek(t.offset))) return yield this._reader.readMessage(e);
			}
			return null;
		});
	}
}, Eg = class extends Sg {
	constructor(e, t) {
		super(e, t);
	}
	_loadVectors(e, t, n) {
		return new lm(t, e.nodes, e.buffers, this.dictionaries, this.schema.metadataVersion).visitMany(n);
	}
};
function e_(e, t) {
	return t && typeof t.autoDestroy == "boolean" ? t.autoDestroy : e.autoDestroy;
}
function* t_(e) {
	let t = gg.from(e);
	try {
		if (!t.open({ autoDestroy: !1 }).closed) do
			yield t;
		while (!t.reset().open().closed);
	} finally {
		t.cancel();
	}
}
function n_(e) {
	return Tt(this, arguments, function* () {
		let t = yield y(gg.from(e));
		try {
			if (!(yield y(t.open({ autoDestroy: !1 }))).closed) do
				yield yield y(t);
			while (!(yield y(t.reset().open())).closed);
		} finally {
			yield y(t.cancel());
		}
	});
}
function r_(e) {
	return new _g(new Eg(e));
}
function i_(e) {
	let t = e.peek(pg + 7 & -8);
	return t && t.byteLength >= 4 ? fg(t) ? new yg(new wg(e.read())) : new _g(new Sg(e)) : new _g(new Sg(function* () {}()));
}
function a_(e) {
	return v(this, void 0, void 0, function* () {
		let t = yield e.peek(pg + 7 & -8);
		return t && t.byteLength >= 4 ? fg(t) ? new yg(new wg(yield e.read())) : new vg(new Cg(e)) : new vg(new Cg(function() {
			return Tt(this, arguments, function* () {});
		}()));
	});
}
function o_(e) {
	return v(this, void 0, void 0, function* () {
		let { size: t } = yield e.stat(), n = new em(e, t);
		return t >= hg && fg(yield n.readAt(0, pg + 7 & -8)) ? new bg(new Tg(n)) : new vg(new Cg(n));
	});
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/visitor/vectorassembler.mjs
var X = class e extends M {
	static assemble(...t) {
		let n = (e) => e.flatMap((e) => Array.isArray(e) ? n(e) : e instanceof th ? e.data.children : e.data), r = new e();
		return r.visitMany(n(t)), r;
	}
	constructor() {
		super(), this._byteLength = 0, this._nodes = [], this._buffers = [], this._bufferRegions = [];
	}
	visit(e) {
		if (e instanceof U) return this.visitMany(e.data), this;
		let { type: t } = e;
		if (!j.isDictionary(t)) {
			let { length: n } = e;
			if (n > 0x7fffffff)
 /* istanbul ignore next */
			throw RangeError("Cannot write arrays larger than 2^31 - 1 in length");
			if (j.isUnion(t)) this.nodes.push(new bh(n, 0));
			else {
				let { nullCount: r } = e;
				j.isNull(t) || s_.call(this, r <= 0 ? /* @__PURE__ */ new Uint8Array() : uf(e.offset, n, e.nullBitmap)), this.nodes.push(new bh(n, r));
			}
		}
		return super.visit(e);
	}
	visitNull(e) {
		return this;
	}
	visitDictionary(e) {
		return this.visit(e.clone(e.type.indices));
	}
	get nodes() {
		return this._nodes;
	}
	get buffers() {
		return this._buffers;
	}
	get byteLength() {
		return this._byteLength;
	}
	get bufferRegions() {
		return this._bufferRegions;
	}
};
function s_(e) {
	let t = e.byteLength + 7 & -8;
	return this.buffers.push(e), this.bufferRegions.push(new yh(this._byteLength, t)), this._byteLength += t, this;
}
function c_(e) {
	return s_.call(this, e.values.subarray(0, e.length * e.stride));
}
function l_(e) {
	let { length: t, values: n, valueOffsets: r } = e, i = A(r[0]), a = A(r[t]), o = Math.min(a - i, n.byteLength - i);
	return s_.call(this, or(-i, t + 1, r)), s_.call(this, n.subarray(i, i + o)), this;
}
function u_(e) {
	let { length: t, valueOffsets: n } = e;
	if (n) {
		let { 0: r, [t]: i } = n;
		return s_.call(this, or(-r, t + 1, n)), this.visit(e.children[0].slice(r, i - r));
	}
	return this.visit(e.children[0]);
}
function d_(e) {
	return this.visitMany(e.type.children.map((t, n) => e.children[n]).filter(Boolean))[0];
}
X.prototype.visitBool = function(e) {
	let t;
	/* istanbul ignore next */
	return e.nullCount >= e.length ? s_.call(this, /* @__PURE__ */ new Uint8Array()) : (t = e.values) instanceof Uint8Array ? s_.call(this, uf(e.offset, e.length, t)) : s_.call(this, df(e.values));
}, X.prototype.visitInt = c_, X.prototype.visitFloat = c_, X.prototype.visitUtf8 = l_, X.prototype.visitLargeUtf8 = l_, X.prototype.visitBinary = l_, X.prototype.visitLargeBinary = l_, X.prototype.visitFixedSizeBinary = c_, X.prototype.visitDate = c_, X.prototype.visitTimestamp = c_, X.prototype.visitTime = c_, X.prototype.visitDecimal = c_, X.prototype.visitList = u_, X.prototype.visitStruct = d_, X.prototype.visitUnion = function(e) {
	let { type: t, length: n, typeIds: r, valueOffsets: i } = e;
	if (s_.call(this, r), t.mode === w.Sparse) return d_.call(this, e);
	if (t.mode === w.Dense) {
		if (e.offset <= 0) return s_.call(this, i), d_.call(this, e);
		{
			let a = new Int32Array(n), o = Object.create(null), s = Object.create(null);
			for (let e, t, c = -1; ++c < n;) (e = r[c]) !== void 0 && ((t = o[e]) === void 0 && (t = o[e] = i[c]), a[c] = i[c] - t, s[e] = (s[e] ?? 0) + 1);
			s_.call(this, a), this.visitMany(e.children.map((e, r) => {
				let i = t.typeIds[r], a = o[i], c = s[i];
				return e.slice(a, Math.min(n, c));
			}));
		}
	}
	return this;
}, X.prototype.visitInterval = c_, X.prototype.visitDuration = c_, X.prototype.visitFixedSizeList = u_, X.prototype.visitMap = u_;
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/ipc/writer.mjs
var f_ = class extends yp {
	static throughNode(e) {
		throw Error("\"throughNode\" not available in this environment");
	}
	static throughDOM(e, t) {
		throw Error("\"throughDOM\" not available in this environment");
	}
	constructor(e) {
		super(), this._position = 0, this._started = !1, this._sink = new xp(), this._schema = null, this._dictionaryBlocks = [], this._recordBatchBlocks = [], this._seenDictionaries = /* @__PURE__ */ new Map(), this._dictionaryDeltaOffsets = /* @__PURE__ */ new Map(), cn(e) || (e = {
			autoDestroy: !0,
			writeLegacyIpcFormat: !1
		}), this._autoDestroy = typeof e.autoDestroy != "boolean" || e.autoDestroy, this._writeLegacyIpcFormat = typeof e.writeLegacyIpcFormat == "boolean" && e.writeLegacyIpcFormat;
	}
	toString(e = !1) {
		return this._sink.toString(e);
	}
	toUint8Array(e = !1) {
		return this._sink.toUint8Array(e);
	}
	writeAll(e) {
		return ln(e) ? e.then((e) => this.writeAll(e)) : dn(e) ? g_(this, e) : h_(this, e);
	}
	get closed() {
		return this._sink.closed;
	}
	[Symbol.asyncIterator]() {
		return this._sink[Symbol.asyncIterator]();
	}
	toDOMStream(e) {
		return this._sink.toDOMStream(e);
	}
	toNodeStream(e) {
		return this._sink.toNodeStream(e);
	}
	close() {
		return this.reset()._sink.close();
	}
	abort(e) {
		return this.reset()._sink.abort(e);
	}
	finish() {
		return this._autoDestroy ? this.close() : this.reset(this._sink, this._schema), this;
	}
	reset(e = this._sink, t = null) {
		return e === this._sink || e instanceof xp ? this._sink = e : (this._sink = new xp(), e && _n(e) ? this.toDOMStream({ type: "bytes" }).pipeTo(e) : e && yn(e) && this.toNodeStream({ objectMode: !1 }).pipe(e)), this._started && this._schema && this._writeFooter(this._schema), this._started = !1, this._dictionaryBlocks = [], this._recordBatchBlocks = [], this._seenDictionaries = /* @__PURE__ */ new Map(), this._dictionaryDeltaOffsets = /* @__PURE__ */ new Map(), t && xm(t, this._schema) || (t == null ? (this._position = 0, this._schema = null) : (this._started = !0, this._schema = t, this._writeSchema(t))), this;
	}
	write(e) {
		let t = null;
		if (!this._sink) throw Error("RecordBatchWriter is closed");
		if (e == null || e instanceof Em && !(t = e.schema) || e instanceof th && !(t = e.schema)) return this.finish() && void 0;
		if (t && !xm(t, this._schema)) {
			if (this._started && this._autoDestroy) return this.close();
			this.reset(this._sink, t);
		}
		e instanceof th ? e instanceof ih || this._writeRecordBatch(e) : e instanceof Em ? this.writeAll(e.batches) : un(e) && this.writeAll(e);
	}
	_writeMessage(e, t = 8) {
		let n = t - 1, r = gh.encode(e), i = r.byteLength, a = this._writeLegacyIpcFormat ? 4 : 8, o = i + a + n & ~n, s = o - i - a;
		return e.headerType === O.RecordBatch ? this._recordBatchBlocks.push(new _p(o, e.bodyLength, this._position)) : e.headerType === O.DictionaryBatch && this._dictionaryBlocks.push(new _p(o, e.bodyLength, this._position)), this._writeLegacyIpcFormat || this._write(Int32Array.of(-1)), this._write(Int32Array.of(o - a)), i > 0 && this._write(r), this._writePadding(s);
	}
	_write(e) {
		if (this._started) {
			let t = S(e);
			t && t.byteLength > 0 && (this._sink.write(t), this._position += t.byteLength);
		}
		return this;
	}
	_writeSchema(e) {
		return this._writeMessage(gh.from(e));
	}
	_writeFooter(e) {
		return this._writeLegacyIpcFormat ? this._write(Int32Array.of(0)) : this._write(Int32Array.of(-1, 0));
	}
	_writeMagic() {
		return this._write(dg);
	}
	_writePadding(e) {
		return e > 0 ? this._write(new Uint8Array(e)) : this;
	}
	_writeRecordBatch(e) {
		let { byteLength: t, nodes: n, bufferRegions: r, buffers: i } = X.assemble(e), a = new _h(e.numRows, n, r), o = gh.from(a, t);
		return this._writeDictionaries(e)._writeMessage(o)._writeBodyBuffers(i);
	}
	_writeDictionaryBatch(e, t, n = !1) {
		let { byteLength: r, nodes: i, bufferRegions: a, buffers: o } = X.assemble(new U([e])), s = new vh(new _h(e.length, i, a), t, n), c = gh.from(s, r);
		return this._writeMessage(c)._writeBodyBuffers(o);
	}
	_writeBodyBuffers(e) {
		let t, n, r;
		for (let i = -1, a = e.length; ++i < a;) (t = e[i]) && (n = t.byteLength) > 0 && (this._write(t), (r = (n + 7 & -8) - n) > 0 && this._writePadding(r));
		return this;
	}
	_writeDictionaries(e) {
		for (let [t, n] of e.dictionaries) {
			let e = n?.data ?? [], r = this._seenDictionaries.get(t), i = this._dictionaryDeltaOffsets.get(t) ?? 0;
			if (!r || r.data[0] !== e[0]) for (let [n, r] of e.entries()) this._writeDictionaryBatch(r, t, n > 0);
			else if (i < e.length) for (let n of e.slice(i)) this._writeDictionaryBatch(n, t, !0);
			this._seenDictionaries.set(t, n), this._dictionaryDeltaOffsets.set(t, e.length);
		}
		return this;
	}
}, p_ = class e extends f_ {
	static writeAll(t, n) {
		let r = new e(n);
		return ln(t) ? t.then((e) => r.writeAll(e)) : dn(t) ? g_(r, t) : h_(r, t);
	}
}, m_ = class e extends f_ {
	static writeAll(t) {
		let n = new e();
		return ln(t) ? t.then((e) => n.writeAll(e)) : dn(t) ? g_(n, t) : h_(n, t);
	}
	constructor() {
		super(), this._autoDestroy = !0;
	}
	_writeSchema(e) {
		return this._writeMagic()._writePadding(2);
	}
	_writeDictionaryBatch(e, t, n = !1) {
		if (!n && this._seenDictionaries.has(t)) throw Error("The Arrow File format does not support replacement dictionaries. ");
		return super._writeDictionaryBatch(e, t, n);
	}
	_writeFooter(e) {
		let t = hp.encode(new hp(e, C.V5, this._recordBatchBlocks, this._dictionaryBlocks));
		return super._writeFooter(e)._write(t)._write(Int32Array.of(t.byteLength))._writeMagic();
	}
};
function h_(e, t) {
	let n = t;
	t instanceof Em && (n = t.batches, e.reset(void 0, t.schema));
	for (let t of n) e.write(t);
	return e.finish();
}
function g_(e, t) {
	return v(this, void 0, void 0, function* () {
		var n, r, i, a, o, s, c;
		try {
			for (n = !0, r = en(t); i = yield r.next(), !(a = i.done); n = !0) {
				c = i.value, n = !1;
				let t = c;
				e.write(t);
			}
		} catch (e) {
			o = { error: e };
		} finally {
			try {
				!n && !a && (s = r.return) && (yield s.call(r));
			} finally {
				if (o) throw o.error;
			}
		}
		return e.finish();
	});
}
// node_modules/@duckdb/duckdb-wasm/node_modules/apache-arrow/ipc/serialization.mjs
function __(e, t = "stream") {
	return (t === "stream" ? p_ : m_).writeAll(e).toUint8Array(!0);
}
// node_modules/@duckdb/duckdb-wasm/dist/duckdb-browser.mjs
var v_ = Object.create, y_ = Object.defineProperty, b_ = Object.getOwnPropertyDescriptor, x_ = Object.getOwnPropertyNames, S_ = Object.getPrototypeOf, C_ = Object.prototype.hasOwnProperty, w_ = (e, t) => () => (t || e((t = { exports: {} }).exports, t), t.exports), T_ = (e, t, n, r) => {
	if (t && typeof t == "object" || typeof t == "function") for (let i of x_(t)) !C_.call(e, i) && i !== n && y_(e, i, {
		get: () => t[i],
		enumerable: !(r = b_(t, i)) || r.enumerable
	});
	return e;
}, E_ = (e, t, n) => (n = e == null ? {} : v_(S_(e)), T_(t || !e || !e.__esModule ? y_(n, "default", {
	value: e,
	enumerable: !0
}) : n, e)), e1 = w_((e, t) => {
	t.exports = Worker;
}), t1 = ((e) => (e[e.UNDEFINED = 0] = "UNDEFINED", e[e.AUTOMATIC = 1] = "AUTOMATIC", e[e.READ_ONLY = 2] = "READ_ONLY", e[e.READ_WRITE = 3] = "READ_WRITE", e))(t1 || {}), n1 = ((e) => (e[e.IDENTIFIER = 0] = "IDENTIFIER", e[e.NUMERIC_CONSTANT = 1] = "NUMERIC_CONSTANT", e[e.STRING_CONSTANT = 2] = "STRING_CONSTANT", e[e.OPERATOR = 3] = "OPERATOR", e[e.KEYWORD = 4] = "KEYWORD", e[e.COMMENT = 5] = "COMMENT", e))(n1 || {}), r1 = ((e) => (e[e.NONE = 0] = "NONE", e[e.DEBUG = 1] = "DEBUG", e[e.INFO = 2] = "INFO", e[e.WARNING = 3] = "WARNING", e[e.ERROR = 4] = "ERROR", e))(r1 || {}), i1 = ((e) => (e[e.NONE = 0] = "NONE", e[e.CONNECT = 1] = "CONNECT", e[e.DISCONNECT = 2] = "DISCONNECT", e[e.OPEN = 3] = "OPEN", e[e.QUERY = 4] = "QUERY", e[e.INSTANTIATE = 5] = "INSTANTIATE", e[e.FILESYSTEM = 6] = "FILESYSTEM", e))(i1 || {}), a1 = ((e) => (e[e.NONE = 0] = "NONE", e[e.OK = 1] = "OK", e[e.ERROR = 2] = "ERROR", e[e.START = 3] = "START", e[e.RUN = 4] = "RUN", e[e.CAPTURE = 5] = "CAPTURE", e))(a1 || {}), o1 = ((e) => (e[e.NONE = 0] = "NONE", e[e.WEB_WORKER = 1] = "WEB_WORKER", e[e.NODE_WORKER = 2] = "NODE_WORKER", e[e.BINDINGS = 3] = "BINDINGS", e[e.ASYNC_DUCKDB = 4] = "ASYNC_DUCKDB", e))(o1 || {}), s1 = class {
	log(e) {}
}, c1 = ((e) => (e[e.SUCCESS = 0] = "SUCCESS", e[e.MAX_ARROW_ERROR = 255] = "MAX_ARROW_ERROR", e[e.DUCKDB_WASM_RETRY = 256] = "DUCKDB_WASM_RETRY", e))(c1 || {}), l1 = class {
	constructor(e, t) {
		this._bindings = e, this._conn = t;
	}
	get bindings() {
		return this._bindings;
	}
	async close() {
		return this._bindings.disconnect(this._conn);
	}
	useUnsafe(e) {
		return e(this._bindings, this._conn);
	}
	async query(e) {
		this._bindings.logger.log({
			timestamp: /* @__PURE__ */ new Date(),
			level: 2,
			origin: 4,
			topic: 4,
			event: 4,
			value: e
		});
		let t = await this._bindings.runQuery(this._conn, e), n = gg.from(t);
		return console.assert(n.isSync(), "Reader is not sync"), new Em(n);
	}
	async send(e, t = !1) {
		this._bindings.logger.log({
			timestamp: /* @__PURE__ */ new Date(),
			level: 2,
			origin: 4,
			topic: 4,
			event: 4,
			value: e
		});
		let n = await this._bindings.startPendingQuery(this._conn, e, t);
		for (; n == null;) {
			if (this._bindings.isDetached()) {
				console.error("cannot send a message since the worker is not set!");
				return;
			}
			n = await this._bindings.pollPendingQuery(this._conn);
		}
		let r = new u1(this._bindings, this._conn, n), i = await gg.from(r);
		return console.assert(i.isAsync()), console.assert(i.isStream()), i;
	}
	async cancelSent() {
		return await this._bindings.cancelPendingQuery(this._conn);
	}
	async getTableNames(e) {
		return await this._bindings.getTableNames(this._conn, e);
	}
	async prepare(e) {
		let t = await this._bindings.createPrepared(this._conn, e);
		return new d1(this._bindings, this._conn, t);
	}
	async insertArrowTable(e, t) {
		let n = __(e, "stream");
		await this.insertArrowFromIPCStream(n, t);
	}
	async insertArrowFromIPCStream(e, t) {
		await this._bindings.insertArrowFromIPCStream(this._conn, e, t);
	}
	async insertCSVFromPath(e, t) {
		await this._bindings.insertCSVFromPath(this._conn, e, t);
	}
	async insertJSONFromPath(e, t) {
		await this._bindings.insertJSONFromPath(this._conn, e, t);
	}
}, u1 = class {
	constructor(e, t, n) {
		this.db = e, this.conn = t, this.header = n, this._first = !0, this._depleted = !1, this._inFlight = null;
	}
	async next() {
		if (this._first) return this._first = !1, {
			done: !1,
			value: this.header
		};
		if (this._depleted) return {
			done: !0,
			value: null
		};
		let e = null;
		for (this._inFlight != null && (e = await this._inFlight, this._inFlight = null); e == null;) e = await this.db.fetchQueryResults(this.conn);
		return this._depleted = e.length == 0, this._depleted || (this._inFlight = this.db.fetchQueryResults(this.conn)), {
			done: this._depleted,
			value: e
		};
	}
	[Symbol.asyncIterator]() {
		return this;
	}
}, d1 = class {
	constructor(e, t, n) {
		this.bindings = e, this.connectionId = t, this.statementId = n;
	}
	async close() {
		await this.bindings.closePrepared(this.connectionId, this.statementId);
	}
	async query(...e) {
		let t = await this.bindings.runPrepared(this.connectionId, this.statementId, e), n = gg.from(t);
		return console.assert(n.isSync()), new Em(n);
	}
	async send(...e) {
		let t = await this.bindings.sendPrepared(this.connectionId, this.statementId, e), n = new u1(this.bindings, this.connectionId, t), r = await gg.from(n);
		return console.assert(r.isAsync()), console.assert(r.isStream()), r;
	}
}, f1 = ((e) => (e.CANCEL_PENDING_QUERY = "CANCEL_PENDING_QUERY", e.CLOSE_PREPARED = "CLOSE_PREPARED", e.COLLECT_FILE_STATISTICS = "COLLECT_FILE_STATISTICS", e.REGISTER_OPFS_FILE_NAME = "REGISTER_OPFS_FILE_NAME", e.CONNECT = "CONNECT", e.COPY_FILE_TO_BUFFER = "COPY_FILE_TO_BUFFER", e.COPY_FILE_TO_PATH = "COPY_FILE_TO_PATH", e.CREATE_PREPARED = "CREATE_PREPARED", e.DISCONNECT = "DISCONNECT", e.DROP_FILE = "DROP_FILE", e.DROP_FILES = "DROP_FILES", e.EXPORT_FILE_STATISTICS = "EXPORT_FILE_STATISTICS", e.FETCH_QUERY_RESULTS = "FETCH_QUERY_RESULTS", e.FLUSH_FILES = "FLUSH_FILES", e.GET_FEATURE_FLAGS = "GET_FEATURE_FLAGS", e.GET_TABLE_NAMES = "GET_TABLE_NAMES", e.GET_VERSION = "GET_VERSION", e.GLOB_FILE_INFOS = "GLOB_FILE_INFOS", e.INSERT_ARROW_FROM_IPC_STREAM = "INSERT_ARROW_FROM_IPC_STREAM", e.INSERT_CSV_FROM_PATH = "IMPORT_CSV_FROM_PATH", e.INSERT_JSON_FROM_PATH = "IMPORT_JSON_FROM_PATH", e.INSTANTIATE = "INSTANTIATE", e.OPEN = "OPEN", e.PING = "PING", e.POLL_PENDING_QUERY = "POLL_PENDING_QUERY", e.REGISTER_FILE_BUFFER = "REGISTER_FILE_BUFFER", e.REGISTER_FILE_HANDLE = "REGISTER_FILE_HANDLE", e.REGISTER_FILE_URL = "REGISTER_FILE_URL", e.RESET = "RESET", e.RUN_PREPARED = "RUN_PREPARED", e.RUN_QUERY = "RUN_QUERY", e.SEND_PREPARED = "SEND_PREPARED", e.START_PENDING_QUERY = "START_PENDING_QUERY", e.TOKENIZE = "TOKENIZE", e))(f1 || {}), p1 = ((e) => (e.CONNECTION_INFO = "CONNECTION_INFO", e.ERROR = "ERROR", e.FEATURE_FLAGS = "FEATURE_FLAGS", e.FILE_BUFFER = "FILE_BUFFER", e.FILE_INFOS = "FILE_INFOS", e.FILE_SIZE = "FILE_SIZE", e.FILE_STATISTICS = "FILE_STATISTICS", e.INSTANTIATE_PROGRESS = "INSTANTIATE_PROGRESS", e.LOG = "LOG", e.PROGRESS_UPDATE = "PROGRESS_UPDATE", e.OK = "OK", e.PREPARED_STATEMENT_ID = "PREPARED_STATEMENT_ID", e.QUERY_PLAN = "QUERY_PLAN", e.QUERY_RESULT = "QUERY_RESULT", e.QUERY_RESULT_CHUNK = "QUERY_RESULT_CHUNK", e.QUERY_RESULT_HEADER = "QUERY_RESULT_HEADER", e.QUERY_RESULT_HEADER_OR_NULL = "QUERY_RESULT_HEADER_OR_NULL", e.REGISTERED_FILE = "REGISTERED_FILE", e.SCRIPT_TOKENS = "SCRIPT_TOKENS", e.SUCCESS = "SUCCESS", e.TABLE_NAMES = "TABLE_NAMES", e.OPFS_FILE_NAMES = "OPFS_FILE_NAMES", e.VERSION_STRING = "VERSION_STRING", e))(p1 || {}), Z = class {
	constructor(e, t) {
		this.promiseResolver = () => {}, this.promiseRejecter = () => {}, this.type = e, this.data = t, this.promise = new Promise((e, t) => {
			this.promiseResolver = e, this.promiseRejecter = t;
		});
	}
};
function m1(e) {
	switch (e.typeId) {
		case k.Binary: return { sqlType: "binary" };
		case k.Bool: return { sqlType: "bool" };
		case k.Date: return { sqlType: "date" };
		case k.DateDay: return { sqlType: "date32[d]" };
		case k.DateMillisecond: return { sqlType: "date64[ms]" };
		case k.Decimal: {
			let t = e;
			return {
				sqlType: "decimal",
				precision: t.precision,
				scale: t.scale
			};
		}
		case k.Float: return { sqlType: "float" };
		case k.Float16: return { sqlType: "float16" };
		case k.Float32: return { sqlType: "float32" };
		case k.Float64: return { sqlType: "float64" };
		case k.Int: return { sqlType: "int32" };
		case k.Int16: return { sqlType: "int16" };
		case k.Int32: return { sqlType: "int32" };
		case k.Int64: return { sqlType: "int64" };
		case k.Uint16: return { sqlType: "uint16" };
		case k.Uint32: return { sqlType: "uint32" };
		case k.Uint64: return { sqlType: "uint64" };
		case k.Uint8: return { sqlType: "uint8" };
		case k.IntervalDayTime: return { sqlType: "interval[dt]" };
		case k.IntervalYearMonth: return { sqlType: "interval[m]" };
		case k.List: return {
			sqlType: "list",
			valueType: m1(e.valueType)
		};
		case k.FixedSizeBinary: return {
			sqlType: "fixedsizebinary",
			byteWidth: e.byteWidth
		};
		case k.Null: return { sqlType: "null" };
		case k.Utf8: return { sqlType: "utf8" };
		case k.Struct: return {
			sqlType: "struct",
			fields: e.children.map((e) => h1(e.name, e.type))
		};
		case k.Map: {
			let t = e;
			return {
				sqlType: "map",
				keyType: m1(t.keyType),
				valueType: m1(t.valueType)
			};
		}
		case k.Time: return { sqlType: "time[s]" };
		case k.TimeMicrosecond: return { sqlType: "time[us]" };
		case k.TimeMillisecond: return { sqlType: "time[ms]" };
		case k.TimeNanosecond: return { sqlType: "time[ns]" };
		case k.TimeSecond: return { sqlType: "time[s]" };
		case k.Timestamp: return {
			sqlType: "timestamp",
			timezone: e.timezone || void 0
		};
		case k.TimestampSecond: return {
			sqlType: "timestamp[s]",
			timezone: e.timezone || void 0
		};
		case k.TimestampMicrosecond: return {
			sqlType: "timestamp[us]",
			timezone: e.timezone || void 0
		};
		case k.TimestampNanosecond: return {
			sqlType: "timestamp[ns]",
			timezone: e.timezone || void 0
		};
		case k.TimestampMillisecond: return {
			sqlType: "timestamp[ms]",
			timezone: e.timezone || void 0
		};
	}
	throw Error(`unsupported arrow type: ${e.toString()}`);
}
function h1(e, t) {
	let n = m1(t);
	return n.name = e, n;
}
var g1 = /'(opfs:\/\/\S*?)'/g;
function _1(e) {
	return [...e.matchAll(g1)].map((e) => e[1]);
}
var v1 = new TextEncoder(), y1 = class {
	constructor(e, t = null) {
		this._onInstantiationProgress = [], this._onExecutionProgress = [], this._worker = null, this._nextMessageId = 0, this._pendingRequests = /* @__PURE__ */ new Map(), this._config = {}, this._logger = e, this._onMessageHandler = this.onMessage.bind(this), this._onErrorHandler = this.onError.bind(this), this._onCloseHandler = this.onClose.bind(this), t != null && this.attach(t);
	}
	get logger() {
		return this._logger;
	}
	get config() {
		return this._config;
	}
	attach(e) {
		this._worker = e, this._worker.addEventListener("message", this._onMessageHandler), this._worker.addEventListener("error", this._onErrorHandler), this._worker.addEventListener("close", this._onCloseHandler);
	}
	detach() {
		this._worker &&= (this._worker.removeEventListener("message", this._onMessageHandler), this._worker.removeEventListener("error", this._onErrorHandler), this._worker.removeEventListener("close", this._onCloseHandler), null);
	}
	async terminate() {
		this._worker &&= (this._worker.terminate(), null);
	}
	async postTask(e, t = []) {
		if (!this._worker) {
			console.error("cannot send a message since the worker is not set!:" + e.type + "," + e.data);
			return;
		}
		let n = this._nextMessageId++;
		return this._pendingRequests.set(n, e), this._worker.postMessage({
			messageId: n,
			type: e.type,
			data: e.data
		}, t), await e.promise;
	}
	onMessage(e) {
		var t;
		let n = e.data;
		switch (n.type) {
			case "PROGRESS_UPDATE":
				for (let e of this._onExecutionProgress) e(n.data);
				return;
			case "LOG":
				this._logger.log(n.data);
				return;
			case "INSTANTIATE_PROGRESS":
				for (let e of this._onInstantiationProgress) e(n.data);
				return;
		}
		let r = this._pendingRequests.get(n.requestId);
		if (!r) console.warn(`unassociated response: [${n.requestId}, ${n.type.toString()}]`);
		else if (this._pendingRequests.delete(n.requestId), n.type == "ERROR") {
			let e = Error(n.data.message);
			e.name = n.data.name, (t = Object.getOwnPropertyDescriptor(e, "stack")) != null && t.writable && (e.stack = n.data.stack), r.promiseRejecter(e);
		} else {
			switch (r.type) {
				case "CLOSE_PREPARED":
				case "COLLECT_FILE_STATISTICS":
				case "COPY_FILE_TO_PATH":
				case "DISCONNECT":
				case "DROP_FILE":
				case "DROP_FILES":
				case "FLUSH_FILES":
				case "INSERT_ARROW_FROM_IPC_STREAM":
				case "IMPORT_CSV_FROM_PATH":
				case "IMPORT_JSON_FROM_PATH":
				case "OPEN":
				case "PING":
				case "REGISTER_FILE_BUFFER":
				case "REGISTER_FILE_HANDLE":
				case "REGISTER_FILE_URL":
				case "RESET":
					if (n.type == "OK") {
						r.promiseResolver(n.data);
						return;
					}
					break;
				case "INSTANTIATE":
					if (this._onInstantiationProgress = [], n.type == "OK") {
						r.promiseResolver(n.data);
						return;
					}
					break;
				case "GLOB_FILE_INFOS":
					if (n.type == "FILE_INFOS") {
						r.promiseResolver(n.data);
						return;
					}
					break;
				case "GET_VERSION":
					if (n.type == "VERSION_STRING") {
						r.promiseResolver(n.data);
						return;
					}
					break;
				case "GET_FEATURE_FLAGS":
					if (n.type == "FEATURE_FLAGS") {
						r.promiseResolver(n.data);
						return;
					}
					break;
				case "GET_TABLE_NAMES":
					if (n.type == "TABLE_NAMES") {
						r.promiseResolver(n.data);
						return;
					}
					break;
				case "REGISTER_OPFS_FILE_NAME":
					if (n.type == "OPFS_FILE_NAMES") {
						r.promiseResolver(n.data);
						return;
					}
					break;
				case "TOKENIZE":
					if (n.type == "SCRIPT_TOKENS") {
						r.promiseResolver(n.data);
						return;
					}
					break;
				case "COPY_FILE_TO_BUFFER":
					if (n.type == "FILE_BUFFER") {
						r.promiseResolver(n.data);
						return;
					}
					break;
				case "EXPORT_FILE_STATISTICS":
					if (n.type == "FILE_STATISTICS") {
						r.promiseResolver(n.data);
						return;
					}
					break;
				case "CONNECT":
					if (n.type == "CONNECTION_INFO") {
						r.promiseResolver(n.data);
						return;
					}
					break;
				case "RUN_PREPARED":
				case "RUN_QUERY":
					if (n.type == "QUERY_RESULT") {
						r.promiseResolver(n.data);
						return;
					}
					break;
				case "SEND_PREPARED":
					if (n.type == "QUERY_RESULT_HEADER") {
						r.promiseResolver(n.data);
						return;
					}
					break;
				case "START_PENDING_QUERY":
				case "POLL_PENDING_QUERY":
					if (n.type == "QUERY_RESULT_HEADER_OR_NULL") {
						r.promiseResolver(n.data);
						return;
					}
					break;
				case "CANCEL_PENDING_QUERY":
					if (n.type == "SUCCESS") {
						r.promiseResolver(n.data);
						return;
					}
					break;
				case "FETCH_QUERY_RESULTS":
					if (n.type == "QUERY_RESULT_CHUNK") {
						r.promiseResolver(n.data);
						return;
					}
					break;
				case "CREATE_PREPARED": if (n.type == "PREPARED_STATEMENT_ID") {
					r.promiseResolver(n.data);
					return;
				}
			}
			r.promiseRejecter(/* @__PURE__ */ Error(`unexpected response type: ${n.type.toString()}`));
		}
	}
	onError(e) {
		console.error(e), console.error(`error in duckdb worker: ${e.message} (${e.filename}:${e.lineno})`), this._pendingRequests.clear();
	}
	onClose() {
		this._pendingRequests.size != 0 && console.warn(`worker terminated with ${this._pendingRequests.size} pending requests`);
	}
	isDetached() {
		return !this._worker;
	}
	async reset() {
		let e = new Z("RESET", null);
		return await this.postTask(e);
	}
	async ping() {
		let e = new Z("PING", null);
		await this.postTask(e);
	}
	async dropFile(e) {
		let t = new Z("DROP_FILE", e);
		return await this.postTask(t);
	}
	async dropFiles(e) {
		let t = new Z("DROP_FILES", e);
		return await this.postTask(t);
	}
	async flushFiles() {
		let e = new Z("FLUSH_FILES", null);
		return await this.postTask(e);
	}
	async instantiate(e, t = null, n = (e) => {}) {
		this._onInstantiationProgress.push(n);
		let r = new Z("INSTANTIATE", [e, t]);
		return await this.postTask(r);
	}
	async getVersion() {
		let e = new Z("GET_VERSION", null);
		return await this.postTask(e);
	}
	async getFeatureFlags() {
		let e = new Z("GET_FEATURE_FLAGS", null);
		return await this.postTask(e);
	}
	async open(e) {
		this._config = e;
		let t = new Z("OPEN", e);
		await this.postTask(t);
	}
	async tokenize(e) {
		let t = new Z("TOKENIZE", e);
		return await this.postTask(t);
	}
	async connectInternal() {
		let e = new Z("CONNECT", null);
		return await this.postTask(e);
	}
	async connect() {
		let e = await this.connectInternal();
		return new l1(this, e);
	}
	async disconnect(e) {
		let t = new Z("DISCONNECT", e);
		await this.postTask(t);
	}
	async runQuery(e, t) {
		if (this.shouldOPFSFileHandling()) {
			let n = await this.registerOPFSFileFromSQL(t);
			try {
				return await this._runQueryAsync(e, t);
			} finally {
				n.length > 0 && await this.dropFiles(n);
			}
		} else return await this._runQueryAsync(e, t);
	}
	async _runQueryAsync(e, t) {
		let n = new Z("RUN_QUERY", [e, t]);
		return await this.postTask(n);
	}
	async startPendingQuery(e, t, n = !1) {
		if (this.shouldOPFSFileHandling()) {
			let r = await this.registerOPFSFileFromSQL(t);
			try {
				return await this._startPendingQueryAsync(e, t, n);
			} finally {
				r.length > 0 && await this.dropFiles(r);
			}
		} else return await this._startPendingQueryAsync(e, t, n);
	}
	async _startPendingQueryAsync(e, t, n = !1) {
		let r = new Z("START_PENDING_QUERY", [
			e,
			t,
			n
		]);
		return await this.postTask(r);
	}
	async pollPendingQuery(e) {
		let t = new Z("POLL_PENDING_QUERY", e);
		return await this.postTask(t);
	}
	async cancelPendingQuery(e) {
		let t = new Z("CANCEL_PENDING_QUERY", e);
		return await this.postTask(t);
	}
	async fetchQueryResults(e) {
		let t = new Z("FETCH_QUERY_RESULTS", e);
		return await this.postTask(t);
	}
	async getTableNames(e, t) {
		let n = new Z("GET_TABLE_NAMES", [e, t]);
		return await this.postTask(n);
	}
	async createPrepared(e, t) {
		let n = new Z("CREATE_PREPARED", [e, t]);
		return await this.postTask(n);
	}
	async closePrepared(e, t) {
		let n = new Z("CLOSE_PREPARED", [e, t]);
		await this.postTask(n);
	}
	async runPrepared(e, t, n) {
		let r = new Z("RUN_PREPARED", [
			e,
			t,
			n
		]);
		return await this.postTask(r);
	}
	async sendPrepared(e, t, n) {
		let r = new Z("SEND_PREPARED", [
			e,
			t,
			n
		]);
		return await this.postTask(r);
	}
	async globFiles(e) {
		let t = new Z("GLOB_FILE_INFOS", e);
		return await this.postTask(t);
	}
	async registerFileText(e, t) {
		let n = v1.encode(t);
		await this.registerFileBuffer(e, n);
	}
	async registerFileURL(e, t, n, r) {
		t === void 0 && (t = e);
		let i = new Z("REGISTER_FILE_URL", [
			e,
			t,
			n,
			r
		]);
		await this.postTask(i);
	}
	async registerEmptyFileBuffer(e) {}
	async registerFileBuffer(e, t) {
		let n = new Z("REGISTER_FILE_BUFFER", [e, t]);
		await this.postTask(n, [t.buffer]);
	}
	async registerFileHandle(e, t, n, r) {
		let i = new Z("REGISTER_FILE_HANDLE", [
			e,
			t,
			n,
			r
		]);
		await this.postTask(i, []);
	}
	async registerOPFSFileName(e, t = "write") {
		var n;
		if ((n = this._config.opfs) != null && n.disabled) throw Error(`Cannot register ${e}: OPFS is disabled in the config (opfs.disabled)`);
		let r = new Z("REGISTER_OPFS_FILE_NAME", [e, t]);
		return await this.postTask(r, []);
	}
	async collectFileStatistics(e, t) {
		let n = new Z("COLLECT_FILE_STATISTICS", [e, t]);
		await this.postTask(n, []);
	}
	async exportFileStatistics(e) {
		let t = new Z("EXPORT_FILE_STATISTICS", e);
		return await this.postTask(t, []);
	}
	async copyFileToBuffer(e) {
		let t = new Z("COPY_FILE_TO_BUFFER", e);
		return await this.postTask(t);
	}
	async copyFileToPath(e, t) {
		let n = new Z("COPY_FILE_TO_PATH", [e, t]);
		await this.postTask(n);
	}
	async insertArrowFromIPCStream(e, t, n) {
		if (t.length == 0) return;
		let r = new Z("INSERT_ARROW_FROM_IPC_STREAM", [
			e,
			t,
			n
		]);
		await this.postTask(r, [t.buffer]);
	}
	async insertCSVFromPath(e, t, n) {
		if (n.columns !== void 0) {
			let e = [];
			for (let t in n.columns) {
				let r = n.columns[t];
				e.push(h1(t, r));
			}
			n.columnsFlat = e, delete n.columns;
		}
		let r = new Z("IMPORT_CSV_FROM_PATH", [
			e,
			t,
			n
		]);
		await this.postTask(r);
	}
	async insertJSONFromPath(e, t, n) {
		if (n.columns !== void 0) {
			let e = [];
			for (let t in n.columns) {
				let r = n.columns[t];
				e.push(h1(t, r));
			}
			n.columnsFlat = e, delete n.columns;
		}
		let r = new Z("IMPORT_JSON_FROM_PATH", [
			e,
			t,
			n
		]);
		await this.postTask(r);
	}
	shouldOPFSFileHandling() {
		var e;
		return this.config.opfs?.fileHandling == "auto" && !((e = this.config.opfs) != null && e.disabled);
	}
	async registerOPFSFileFromSQL(e) {
		let t = _1(e), n = /\bATTACH\b/i.test(e) ? "write" : "read", r = [];
		for (let e of t) try {
			r.push(...await this.registerOPFSFileName(e, n));
		} catch (t) {
			throw console.error(t), /* @__PURE__ */ Error("File Not found:" + e);
		}
		return r;
	}
};
new TextDecoder();
var b1 = ((e) => (e[e.BUFFER = 0] = "BUFFER", e[e.NODE_FS = 1] = "NODE_FS", e[e.BROWSER_FILEREADER = 2] = "BROWSER_FILEREADER", e[e.BROWSER_FSACCESS = 3] = "BROWSER_FSACCESS", e[e.HTTP = 4] = "HTTP", e[e.S3 = 5] = "S3", e[e.JS_BUFFER = 6] = "JS_BUFFER", e))(b1 || {}), x1 = {
	name: "@duckdb/duckdb-wasm",
	version: "1.33.1-dev136.0",
	description: "DuckDB powered by WebAssembly",
	license: "MIT",
	repository: {
		type: "git",
		url: "https://github.com/duckdb/duckdb-wasm.git"
	},
	keywords: [
		"sql",
		"duckdb",
		"relational",
		"database",
		"data",
		"query",
		"wasm",
		"analytics",
		"olap",
		"arrow",
		"parquet",
		"json",
		"csv"
	],
	dependencies: { "apache-arrow": "^17.0.0" },
	devDependencies: {
		"@types/emscripten": "^1.39.10",
		"@types/jasmine": "^5.1.13",
		"@typescript-eslint/eslint-plugin": "^6.21.0",
		"@typescript-eslint/parser": "^6.21.0",
		esbuild: "^0.20.2",
		eslint: "^8.57.0",
		"eslint-plugin-jasmine": "^4.1.3",
		"eslint-plugin-react": "^7.37.5",
		"fast-glob": "^3.3.2",
		jasmine: "^5.13.0",
		"jasmine-core": "^5.1.2",
		"jasmine-spec-reporter": "^7.0.0",
		"js-sha256": "^0.11.1",
		karma: "^6.4.2",
		"karma-chrome-launcher": "^3.2.0",
		"karma-coverage": "^2.2.1",
		"karma-firefox-launcher": "^2.1.3",
		"karma-jasmine": "^5.1.0",
		"karma-jasmine-html-reporter": "^2.1.0",
		"karma-sourcemap-loader": "^0.4.0",
		"karma-spec-reporter": "^0.0.36",
		"make-dir": "^4.0.0",
		nyc: "^15.1.0",
		prettier: "^3.2.5",
		puppeteer: "^22.8.0",
		rimraf: "^5.0.5",
		s3rver: "^3.7.1",
		typedoc: "^0.28.15",
		typescript: "^5.3.3",
		"wasm-feature-detect": "^1.6.1",
		"web-worker": "^1.2.0"
	},
	scripts: {
		"build:debug": "node bundle.mjs debug && tsc --emitDeclarationOnly",
		"build:release": "node bundle.mjs release && tsc --emitDeclarationOnly",
		docs: "typedoc",
		format: "prettier --write \"**/*.+(js|ts)\"",
		report: "node ./coverage.mjs",
		"test:node": "node --enable-source-maps ../../node_modules/jasmine/bin/jasmine ./dist/tests-node.cjs",
		"test:node:debug": "node --inspect-brk --enable-source-maps ../../node_modules/jasmine/bin/jasmine ./dist/tests-node.cjs",
		"test:node:coverage": "nyc -r json --report-dir ./coverage/node node ../../node_modules/jasmine/bin/jasmine ./dist/tests-node.cjs",
		"test:firefox": "karma start ./karma/tests-firefox.cjs",
		"test:chrome": "karma start ./karma/tests-chrome.cjs",
		"test:chrome:threads": "karma start ./karma/tests-chrome-threads.cjs",
		"test:chrome:threads:smoke": "karma start ./karma/threads-smoke-chrome.cjs",
		"test:chrome:httpfs": "karma start ./karma/httpfs-chrome.cjs",
		"test:chrome:coverage": "karma start ./karma/tests-chrome-coverage.cjs",
		"test:browser": "karma start ./karma/tests-all.cjs",
		"test:browser:debug": "karma start ./karma/tests-debug.cjs",
		test: "npm run test:chrome && npm run test:node",
		"test:coverage": "npm run test:chrome:coverage && npm run test:node:coverage && npm run report",
		lint: "eslint src test"
	},
	files: [
		"dist",
		"!dist/tests-*",
		"!dist/duckdb-browser-base.worker.js.map",
		"!dist/types/test"
	],
	main: "dist/duckdb-browser.cjs",
	module: "dist/duckdb-browser.mjs",
	types: "dist/duckdb-browser.d.ts",
	jsdelivr: "dist/duckdb-browser.cjs",
	unpkg: "dist/duckdb-browser.mjs",
	sideEffects: !1,
	browser: {
		fs: !1,
		path: !1,
		perf_hooks: !1,
		os: !1,
		worker_threads: !1
	},
	exports: {
		"./dist/duckdb-base.wasm": "./dist/duckdb-base.wasm",
		"./dist/duckdb-threads.wasm": "./dist/duckdb-threads.wasm",
		"./dist/duckdb-browser": "./dist/duckdb-browser.mjs",
		"./dist/duckdb-browser.cjs": "./dist/duckdb-browser.cjs",
		"./dist/duckdb-browser.mjs": "./dist/duckdb-browser.mjs",
		"./dist/duckdb-browser-threads.pthread.worker.js": "./dist/duckdb-browser-threads.pthread.worker.js",
		"./dist/duckdb-browser-threads.worker.js": "./dist/duckdb-browser-threads.worker.js",
		"./dist/duckdb-browser-base.worker.js": "./dist/duckdb-browser-base.worker.js",
		"./dist/duckdb-node": "./dist/duckdb-node.cjs",
		"./dist/duckdb-node.cjs": "./dist/duckdb-node.cjs",
		"./dist/duckdb-node-blocking": "./dist/duckdb-node-blocking.cjs",
		"./dist/duckdb-node-blocking.cjs": "./dist/duckdb-node-blocking.cjs",
		"./dist/duckdb-node-base.worker.cjs": "./dist/duckdb-node-base.worker.cjs",
		"./blocking": {
			node: {
				types: "./dist/duckdb-node-blocking.d.ts",
				require: "./dist/duckdb-node-blocking.cjs",
				import: "./dist/duckdb-node-blocking.cjs"
			},
			types: "./dist/duckdb-node-blocking.d.ts",
			import: "./dist/duckdb-node-blocking.mjs",
			require: "./dist/duckdb-node-blocking.cjs"
		},
		".": {
			browser: {
				types: "./dist/duckdb-browser.d.ts",
				import: "./dist/duckdb-browser.mjs",
				require: "./dist/duckdb-browser.cjs"
			},
			node: {
				types: "./dist/duckdb-node.d.ts",
				import: "./dist/duckdb-node.cjs",
				require: "./dist/duckdb-node.cjs"
			},
			types: "./dist/duckdb-browser.d.ts",
			import: "./dist/duckdb-browser.mjs",
			require: "./dist/duckdb-browser.cjs"
		}
	}
};
x1.name, x1.version;
var S1 = x1.version.split(".");
S1[0], S1[1], S1[2], E_(e1());
// node_modules/apache-arrow/enum.mjs
var Q;
{
	let e = Q ||= {};
	e[e.NONE = 0] = "NONE", e[e.Null = 1] = "Null", e[e.Int = 2] = "Int", e[e.Float = 3] = "Float", e[e.Binary = 4] = "Binary", e[e.Utf8 = 5] = "Utf8", e[e.Bool = 6] = "Bool", e[e.Decimal = 7] = "Decimal", e[e.Date = 8] = "Date", e[e.Time = 9] = "Time", e[e.Timestamp = 10] = "Timestamp", e[e.Interval = 11] = "Interval", e[e.List = 12] = "List", e[e.Struct = 13] = "Struct", e[e.Union = 14] = "Union", e[e.FixedSizeBinary = 15] = "FixedSizeBinary", e[e.FixedSizeList = 16] = "FixedSizeList", e[e.Map = 17] = "Map", e[e.Duration = 18] = "Duration", e[e.LargeBinary = 19] = "LargeBinary", e[e.LargeUtf8 = 20] = "LargeUtf8", e[e.LargeList = 21] = "LargeList", e[e.BinaryView = 23] = "BinaryView", e[e.Utf8View = 24] = "Utf8View", e[e.Dictionary = -1] = "Dictionary", e[e.Int8 = -2] = "Int8", e[e.Int16 = -3] = "Int16", e[e.Int32 = -4] = "Int32", e[e.Int64 = -5] = "Int64", e[e.Uint8 = -6] = "Uint8", e[e.Uint16 = -7] = "Uint16", e[e.Uint32 = -8] = "Uint32", e[e.Uint64 = -9] = "Uint64", e[e.Float16 = -10] = "Float16", e[e.Float32 = -11] = "Float32", e[e.Float64 = -12] = "Float64", e[e.DateDay = -13] = "DateDay", e[e.DateMillisecond = -14] = "DateMillisecond", e[e.TimestampSecond = -15] = "TimestampSecond", e[e.TimestampMillisecond = -16] = "TimestampMillisecond", e[e.TimestampMicrosecond = -17] = "TimestampMicrosecond", e[e.TimestampNanosecond = -18] = "TimestampNanosecond", e[e.TimeSecond = -19] = "TimeSecond", e[e.TimeMillisecond = -20] = "TimeMillisecond", e[e.TimeMicrosecond = -21] = "TimeMicrosecond", e[e.TimeNanosecond = -22] = "TimeNanosecond", e[e.DenseUnion = -23] = "DenseUnion", e[e.SparseUnion = -24] = "SparseUnion", e[e.IntervalDayTime = -25] = "IntervalDayTime", e[e.IntervalYearMonth = -26] = "IntervalYearMonth", e[e.DurationSecond = -27] = "DurationSecond", e[e.DurationMillisecond = -28] = "DurationMillisecond", e[e.DurationMicrosecond = -29] = "DurationMicrosecond", e[e.DurationNanosecond = -30] = "DurationNanosecond", e[e.IntervalMonthDayNano = -31] = "IntervalMonthDayNano";
}
var C1;
{
	let e = C1 ||= {};
	e[e.OFFSET = 0] = "OFFSET", e[e.DATA = 1] = "DATA", e[e.VALIDITY = 2] = "VALIDITY", e[e.TYPE = 3] = "TYPE";
}
// src/engine/duckdb/cells.ts
var w1 = class extends Error {
	name = "CellError";
	constructor(e, t, n) {
		let r = Q[t.typeId] ?? `type id ${t.typeId}`;
		super(`column or field ${JSON.stringify(e)} of Arrow type ${r} ${n} · CAST it in the query to VARCHAR, BIGINT, DOUBLE or BLOB`);
	}
}, T1 = (e, t) => (n, r) => {
	if (e(n)) return n;
	throw new w1(r.name, r.type, `holds a ${typeof n} where ${t} was expected`);
}, E1 = (e) => typeof e == "number", e0 = (e) => E1(e) || typeof e == "bigint", t0 = (e) => typeof e == "string", n0 = (e) => typeof e == "boolean", r0 = (e) => e instanceof Uint8Array, i0 = (e) => typeof e == "object" && !!e, a0 = (e) => i0(e) && Symbol.iterator in e, o0 = Symbol.for("isArrowBigNum"), s0 = (e) => i0(e) && o0 in e, c0 = T1(E1, "a number"), l0 = T1(e0, "a number or a bigint"), u0 = T1(s0, "Arrow's decimal"), d0 = T1(a0, "an iterable list"), f0 = T1(i0, "an object of fields"), p0 = (e, t) => new Date(c0(e, t)).toISOString().slice(0, 10), m0 = [
	1n,
	1000n,
	1000000n,
	1000000000n
], h0 = (e) => String(e).padStart(2, "0");
function g0(e, t, n) {
	let r = l0(e, t);
	if (typeof r == "number" && !Number.isInteger(r)) throw new w1(t.name, t.type, "holds a time that is not a whole count of its unit");
	let i = BigInt(r);
	if (i < 0n || i >= 86400n * n) throw new w1(t.name, t.type, "holds a time outside one day");
	return i;
}
function _0(e, t) {
	let [n] = t.type.children ?? [];
	if (n === void 0) throw new w1(t.name, t.type, "is not a list of one item type");
	return Array.from(d0(e, t), (e) => y0(e, n));
}
var v0 = /* @__PURE__ */ new Map([
	[Q.Null, () => null],
	[Q.Bool, T1(n0, "a boolean")],
	[Q.Int, l0],
	[Q.Float, c0],
	[Q.Utf8, T1(t0, "a string")],
	[Q.Binary, T1(r0, "a Uint8Array")],
	[Q.Decimal, function(e, t) {
		let n = t.type.scale ?? 0, r = String(u0(e, t));
		if (!/^-?\d+$/.test(r)) throw new w1(t.name, t.type, "holds a decimal whose text is not Arrow's unscaled integer");
		let i = r.startsWith("-") ? "-" : "", a = r.slice(i.length).padStart(n + 1, "0");
		return n === 0 ? `${i}${a}` : `${i}${a.slice(0, -n)}.${a.slice(-n)}`;
	}],
	[Q.Date, p0],
	[Q.Time, function(e, t) {
		let n = m0[t.type.unit ?? -1];
		if (n === void 0) throw new w1(t.name, t.type, "holds a time in a unit the engine does not read");
		let r = g0(e, t, n), i = r / n, a = [
			i / 3600n,
			i / 60n % 60n,
			i % 60n
		].map(h0).join(":"), o = String(r % n).padStart(String(n).length - 1, "0").replace(/0+$/, "");
		return o === "" ? a : [a, o].join(".");
	}],
	[Q.List, _0],
	[Q.FixedSizeList, _0],
	[Q.Struct, function(e, t) {
		let n = f0(e, t);
		return Object.fromEntries((t.type.children ?? []).map((e) => [e.name, y0(n[e.name], e)]));
	}],
	[Q.Dictionary, function(e, t) {
		let { dictionary: n } = t.type;
		if (n === void 0) throw new w1(t.name, t.type, "has no value type");
		return y0(e, {
			name: t.name,
			type: n
		});
	}]
]);
function y0(e, t) {
	if (e == null) return null;
	let n = v0.get(t.type.typeId);
	if (n === void 0) throw new w1(t.name, t.type, "has no cell type in the engine");
	return n(e, t);
}
function b0(e) {
	let t = e.schema.fields.map((t, n) => {
		let r = e.getChildAt(n);
		if (r === null) throw new w1(t.name, t.type, "has no values in the result");
		return {
			field: t,
			vector: r
		};
	}), n = Array.from({ length: e.numRows }, (e, n) => t.map(({ field: e, vector: t }) => y0(t.get(n), e)));
	return {
		columns: t.map(({ field: e }) => e.name),
		rows: n
	};
}
// src/engine/duckdb/columns.ts
var x0 = {
	8: "TINYINT",
	16: "SMALLINT",
	32: "INTEGER",
	64: "BIGINT"
}, S0 = /* @__PURE__ */ new Map([
	[Q.Null, () => "NULL"],
	[Q.Bool, () => "BOOLEAN"],
	[Q.Int, ({ bitWidth: e = 64, isSigned: t = !0 }) => `${t ? "" : "U"}${x0[e] ?? `INT${e}`}`],
	[Q.Float, ({ precision: e }) => e === 2 ? "DOUBLE" : "FLOAT"],
	[Q.Utf8, () => "VARCHAR"],
	[Q.LargeUtf8, () => "VARCHAR"],
	[Q.Binary, () => "BLOB"],
	[Q.Decimal, ({ precision: e = 0, scale: t = 0 }) => `DECIMAL(${e},${t})`],
	[Q.Date, () => "DATE"],
	[Q.Timestamp, () => "TIMESTAMP"],
	[Q.Time, () => "TIME"],
	[Q.List, ({ children: e }) => `${C0(e?.[0]?.type)}[]`],
	[Q.Struct, ({ children: e }) => `STRUCT(${(e ?? []).map((e) => `${e.name} ${C0(e.type)}`).join(", ")})`],
	[Q.Dictionary, ({ dictionary: e }) => C0(e)]
]);
function C0(e) {
	return e === void 0 ? "UNKNOWN" : S0.get(e.typeId)?.(e) ?? Q[e.typeId] ?? `type id ${e.typeId}`;
}
var w0 = class {
	#e;
	#t;
	#n = 0;
	constructor(e, t) {
		this.#e = t, this.#t = e.map((e) => ({
			field: e,
			cells: [],
			refusal: { kind: "none" }
		}));
	}
	get full() {
		return this.#n >= this.#e;
	}
	add(e) {
		let t = Math.min(e.numRows, this.#e - this.#n);
		return this.#t.forEach((n, r) => T0(n, e, r, t)), this.#n += t, t === e.numRows;
	}
	answer(e) {
		let t = this.#t.map(({ field: e, cells: t, refusal: n }) => ({
			name: e.name,
			type: C0(e.type),
			cells: n.kind === "none" ? {
				kind: "read",
				value: t
			} : {
				kind: "unavailable",
				reason: n.reason
			}
		}));
		return {
			kind: "rows",
			rowCount: this.#n,
			columns: t,
			extent: e
		};
	}
};
function T0(e, t, n, r) {
	if (e.refusal.kind === "refused") return;
	let i = t.getChildAt(n);
	try {
		if (i === null) throw new w1(e.field.name, e.field.type, "has no values in the result");
		for (let t = 0; t < r; t += 1) e.cells.push(y0(i.get(t), e.field));
	} catch (t) {
		if (!(t instanceof w1)) throw t;
		e.refusal = {
			kind: "refused",
			reason: t.message
		}, e.cells.length = 0;
	}
}
// src/engine/ports/queries.ts
var E0 = "call start() and wait for it first", ev = {
	"not-running": E0,
	"data-refused": "give the query data the engine reads; the reason is the engine's",
	"query-failed": "correct the query"
}, tv = class extends Error {
	sql;
	failure;
	reason;
	name = "QueryError";
	constructor(e, t, n) {
		super(`${n} · query ${JSON.stringify(e)} · ${ev[t]}`), this.sql = e, this.failure = t, this.reason = n;
	}
}, nv = (e) => e instanceof Error ? e.message : String(e), rv = { kind: "cancelled" };
function iv(e) {
	let t = typeof e == "object" && e && "fields" in e ? e.fields : [];
	return Array.isArray(t) ? t : [];
}
async function av(e) {
	await (await e.send("SELECT 1 AS released", !0)).readAll();
}
async function ov(e, t, n, r) {
	let i = await e.send(t, !0), a = "none", o = !1;
	try {
		for await (let e of i) {
			if (r()) return rv;
			if (!(a = a === "none" ? new w0(iv(e.schema), n) : a).add(e)) return a.answer({
				kind: "cut",
				cap: n
			});
		}
		return o = !0, r() ? rv : (a === "none" ? new w0(iv(i.schema), n) : a).answer({ kind: "whole" });
	} finally {
		o || await av(e);
	}
}
function sv(e, t, n) {
	let r = !1, i = () => r;
	return {
		answer: e.then((e) => ov(e, t, n, i)).catch((e) => r ? rv : {
			kind: "refused",
			message: nv(e)
		}),
		cancel: () => {
			r = !0, e.then((e) => e.cancelSent()).catch(() => !1);
		}
	};
}
// src/engine/ports/files.ts
var cv = (e) => e, lv = class extends Error {
	reason;
	name = "FileError";
	constructor(e, t, n) {
		super(`${e}: ${t} · ${n}`), this.reason = t;
	}
}, uv = (e) => ({
	phase: e,
	release: []
}), dv = (e, t) => "work" in e && e.work === t, fv = class extends Error {
	name = "ReleaseError";
	constructor(e, t) {
		super(`${e} was not released: ${t} · reload the page, and report it when it persists`);
	}
}, pv = (e, t) => t instanceof Error ? t : new fv(e, String(t)), mv = class {
	#e;
	#t;
	#n = /* @__PURE__ */ new Set();
	constructor(e, t) {
		this.#e = e, this.#t = t;
	}
	get phase() {
		return this.#e;
	}
	subscribe(e) {
		return this.#n.add(e), e(this.#t.project(this.#e)), () => this.#n.delete(e);
	}
	async send(e) {
		let t = this.#e, { phase: n, release: r } = this.#t.transition(t, e);
		if (this.#e = n, n !== t) for (let e of this.#n) e(this.#t.project(n));
		let i = (e) => this.#t.releaseFailed(pv(this.#t.releases, e));
		await Promise.all(r.map((e) => this.#t.release(e).catch(i)));
	}
	track(e, t, n) {
		return e.then((e) => this.send(t(e)), (e) => this.send(n(e))), e;
	}
	async settled() {
		let e = this.#e;
		return "work" in e ? (await Promise.resolve(e.work).catch(() => void 0), this.settled()) : e;
	}
}, hv = {
	worker: "serve duckdb-browser-base.worker.js of @duckdb/duckdb-wasm there, as JavaScript",
	wasm: "serve duckdb-base.wasm of the same @duckdb/duckdb-wasm as the worker there, as application/wasm",
	open: "reload the page, and report it when it persists",
	extension: "serve the oxedi extension built for DuckDB-WASM under that repository"
}, gv = class extends Error {
	stage;
	url;
	name = "EngineBootError";
	constructor(e, t, n) {
		super(`${n} · ${t} · ${hv[e]}`), this.stage = e, this.url = t;
	}
};
function _v(e, t, n, r) {
	return e instanceof gv ? e : new gv(t, n, `${r}: ${nv(e)}`);
}
async function vv(e, t, n) {
	try {
		return await Promise.race([e.run(t), n]);
	} catch (n) {
		throw _v(n, e.stage, t.urls[e.url], e.failure);
	}
}
async function yv(e, t, n, r) {
	for (let n of t) await vv(n, e, r);
	return vv(n, e, r);
}
// src/engine/duckdb/lifecycle.ts
var bv = (e) => e.kind === "starting" || e.kind === "ready";
function xv(e, t) {
	switch (t.kind) {
		case "start": return uv(bv(e) ? e : {
			kind: "starting",
			work: t.begin()
		});
		case "booted": return dv(e, t.work) ? uv({
			kind: "ready",
			running: t.running
		}) : {
			phase: e,
			release: [t.running]
		};
		case "boot-failed": return uv(dv(e, t.work) ? {
			kind: "failed",
			error: t.error
		} : e);
		case "stop": return {
			phase: { kind: "stopped" },
			release: e.kind === "ready" ? [e.running] : []
		};
	}
}
function Sv(e) {
	return e.kind === "ready" ? {
		kind: "ready",
		version: e.running.version
	} : e.kind === "failed" ? {
		kind: "failed",
		stage: e.error.stage,
		message: e.error.message
	} : { kind: e.kind };
}
var Cv = class {
	#e;
	#t;
	constructor(e, t, n) {
		this.#e = e;
		let r = {
			transition: xv,
			project: Sv,
			release: t,
			releases: "the running engine",
			releaseFailed: n
		};
		this.#t = new mv({ kind: "idle" }, r);
	}
	subscribe(e) {
		return this.#t.subscribe(e);
	}
	async start() {
		this.#t.send({
			kind: "start",
			begin: () => this.#n()
		});
		let e = await this.#t.settled();
		if (e.kind === "failed") throw e.error;
	}
	async stop() {
		await this.#t.send({ kind: "stop" });
	}
	async running(e) {
		let t = await this.#t.settled();
		if (t.kind === "ready") return t.running;
		throw e(t.kind);
	}
	#n() {
		let e = this.#e();
		return this.#t.track(e, (t) => ({
			kind: "booted",
			work: e,
			running: t
		}), (t) => ({
			kind: "boot-failed",
			work: e,
			error: _v(t, "worker", "the worker", "the engine did not boot")
		}));
	}
}, wv = [
	{
		stage: "wasm",
		url: "wasm",
		failure: "the engine's wasm did not load",
		run: async ({ db: e, urls: t }) => {
			await e.instantiate(t.wasm);
		}
	},
	{
		stage: "open",
		url: "extensions",
		failure: "the database did not open",
		run: ({ db: e, urls: t }) => e.open({
			extensionRepository: t.extensions,
			allowUnsignedExtensions: !0
		})
	},
	{
		stage: "extension",
		url: "extensions",
		failure: "the oxedi extension did not load from the repository",
		run: 
		// src/engine/duckdb/adapter.ts
		async function({ db: e }) {
			let t = await e.connect();
			try {
				await t.query("LOAD oxedi");
			} finally {
				await t.close();
			}
		}
	}
], Tv = {
	stage: "open",
	url: "extensions",
	failure: "no connection opened",
	run: async ({ db: e }) => ({
		db: e,
		connection: await e.connect(),
		free: await e.connect(),
		version: await e.getVersion()
	})
};
async function Ev(e) {
	let t = new Worker(e.worker);
	return yv({
		urls: e,
		db: new y1(new s1(), t)
	}, wv, Tv, function(e, t) {
		return new Promise((n, r) => {
			e.addEventListener("error", () => r(new gv("worker", t, "the engine's worker did not load")), { once: !0 });
		});
	}(t, e.worker)).catch((e) => {
		throw t.terminate(), e;
	});
}
var ey = (e) => nv(e).startsWith("Invalid Input Error:") ? "data-refused" : "query-failed";
async function ty(e, t, n) {
	if (n.length === 0) return e.query(t);
	let r = await e.prepare(t);
	try {
		return await r.query(...n);
	} finally {
		await r.close();
	}
}
var ny = ".x12", ry = "reload the page, and report it when it persists", iy = class extends Cv {
	urls;
	constructor(e, t) {
		super(() => Ev(e), ({ db: e }) => e.terminate(), t), this.urls = e;
	}
	run(e, t) {
		return this.#e(e, t, ({ connection: e }) => e);
	}
	runFree(e, t) {
		return this.#e(e, t, ({ free: e }) => e);
	}
	send(e, t) {
		return sv(this.running((t) => new tv(e, "not-running", `the engine is ${t}`)).then(({ free: e }) => e), e, t);
	}
	async #e(e, t, n) {
		let r = await this.running((t) => new tv(e, "not-running", `the engine is ${t}`));
		try {
			return b0(await ty(n(r), e, t));
		} catch (t) {
			throw new tv(e, ey(t), nv(t));
		}
	}
	async register(e) {
		let t = cv(`${crypto.randomUUID()}${ny}`);
		return await this.#t("the file was not registered with the engine", (n) => n.registerFileBuffer(t, e)), t;
	}
	async release(e) {
		await this.#t("the file was not released from the engine", (t) => t.dropFile(e));
	}
	async #t(e, t) {
		let { db: n } = await this.running((t) => new lv(e, `the engine is ${t}`, E0));
		await t(n).catch((t) => {
			throw new lv(e, nv(t), ry);
		});
	}
}, ay = "write the same-origin path that serves the engine, such as /engine/", oy = class extends Error {
	problem;
	value;
	name = "EngineBaseError";
	constructor(e, t, n, r) {
		super(`engine-base ${JSON.stringify(t)} ${n} · ${r}`), this.problem = e, this.value = t;
	}
};
function sy(e, t) {
	if (e.trim() === "") throw new oy("empty", e, "is empty", "give it a value: the same-origin path that serves the engine, such as /engine/");
	let n = function(e, t) {
		try {
			return new URL(e, t);
		} catch {
			throw new oy("malformed", e, "is not a URL", ay);
		}
	}(e, t), r = new URL(t).origin;
	if (n.origin !== r) throw new oy("cross-origin", e, `is on ${n.origin}, not on this page's ${r}`, ay);
	if (!n.pathname.endsWith("/") || n.search !== "" || n.hash !== "") throw new oy("not-a-folder", e, "is not a folder: it must end with / and hold no query or fragment", `write ${n.pathname.replace(/\/?$/, "/")}`);
	return n;
}
function cy(e, t) {
	let n = sy(e, t), r = (e) => new URL(e, n).href;
	return {
		worker: r("duckdb/duckdb-browser-base.worker.js"),
		wasm: r("duckdb/duckdb-base.wasm"),
		extensions: r("extensions")
	};
}
// src/engine/file/mask.ts
var ly = 32, uy = "[mask key]", dy = class e {
	#e;
	constructor(e) {
		this.#e = e;
	}
	static random() {
		return new e(crypto.getRandomValues(new Uint8Array(ly)));
	}
	sqlValue() {
		return Array.from(this.#e, (e) => e.toString(16).padStart(2, "0")).join("");
	}
	toString() {
		return uy;
	}
	toJSON() {
		return uy;
	}
}, fy = class extends Error {
	query;
	name = "ShapeError";
	constructor(e, t, n, r) {
		super(`${e}: ${t} is ${n}, expected ${r} · serve the oxedi extension built for this viewer`), this.query = e;
	}
}, py = "a whole number from 0 to 2^53 - 1", my = (e) => typeof e == "string", hy = (e) => e instanceof Uint8Array, gy = (e) => (typeof e == "number" || typeof e == "bigint") && e >= 0 && Number.isSafeInteger(Number(e)), _y = (e) => e === null ? "NULL" : e instanceof Uint8Array ? "bytes" : Array.isArray(e) ? "a list" : `a ${typeof e}`, vy = class {
	#e;
	#t;
	#n;
	constructor(e, t, n) {
		this.#e = e, this.#t = t, this.#n = n;
	}
	text(e) {
		let t = this.#r(e, "text");
		return my(t) ? t : this.#i(e, t, "text");
	}
	textOrNull(e) {
		let t = this.#r(e, "text or NULL");
		return t === null || my(t) ? t : this.#i(e, t, "text or NULL");
	}
	bytes(e) {
		let t = this.#r(e, "bytes");
		return hy(t) ? t : this.#i(e, t, "bytes");
	}
	countOrNull(e) {
		let t = this.#r(e, `${py} or NULL`);
		return t === null ? null : gy(t) ? Number(t) : this.#i(e, t, `${py} or NULL`);
	}
	count(e) {
		let t = this.#r(e, py);
		return gy(t) ? Number(t) : this.#i(e, t, py);
	}
	#r(e, t) {
		let n = this.#n[this.#t.indexOf(e)];
		if (n !== void 0) return n;
		throw new fy(this.#e, `column ${JSON.stringify(e)}`, `not among the result's columns ${this.#t.join(", ")}`, t);
	}
	#i(e, t, n) {
		throw new fy(this.#e, `column ${JSON.stringify(e)}`, _y(t), n);
	}
};
function yy(e, t, n) {
	return {
		name: e,
		sql: t,
		decode: ({ columns: t, rows: r }) => {
			let [i, ...a] = r;
			if (i === void 0 || a.length > 0) throw new fy(e, "the result", `${r.length} rows`, "exactly 1 row");
			return n(new vy(e, t, i));
		}
	};
}
async function by(e, t, n = []) {
	return t.decode(await e.run(t.sql, n));
}
// src/engine/ports/repository.ts
var xy = class extends Error {
	name = "StaleError";
	constructor(e) {
		super(`${e}: the file was closed or its mask changed since this repository was handed out · read from the loaded file the viewer holds now`);
	}
}, Sy = (e) => (t) => {
	if (!e()) throw new xy(t);
}, Cy = 1e4, wy = /^[a-z0-9-]+\.x12$/, Ty = /^[0-9a-f]{32,}$/, Ey = /^[0-9]{3}$/, e2 = /^[A-Z][A-Z0-9]{0,15}$/, t2 = class e {
	#e;
	constructor(e) {
		this.#e = e;
	}
	static handle(t) {
		if (!wy.test(t)) throw RangeError(`the file's handle ${JSON.stringify(t)} is not one a registry makes (letters, digits and dashes, then .x12) · register the file and use the handle it gives`);
		return new e(t);
	}
	static key(t) {
		if (!Ty.test(t.sqlValue())) throw RangeError("the mask key is not 16 or more bytes of lowercase hex · make the key with MaskKey.random()");
		return new e(t.sqlValue());
	}
	static transactionSet(t) {
		if (!Ey.test(t)) throw RangeError(`the transaction set ${JSON.stringify(t)} is not three digits · give the set the file table names`);
		return new e(t);
	}
	static guide(t) {
		if (!e2.test(t)) throw RangeError(`the guide ${JSON.stringify(t)} is not a letter and up to 15 letters and digits, uppercase · give the guide the file table names`);
		return new e(t);
	}
	sql() {
		return `'${this.#e}'`;
	}
	toString() {
		return "[SQL literal]";
	}
}, n2 = (e) => `temp.${e}`, r2 = { kind: "none" }, i2 = (e, t) => ({
	kind: "set",
	set: t2.transactionSet(e),
	guide: t2.guide(t)
}), a2 = (e) => e.kind === "none" ? "" : `, transaction := ${e.set.sql()}, guide := ${e.guide.sql()}`;
function o2({ name: e, from: t }, n, r) {
	let i = n === "masked" ? ", mask_key := ?" : "";
	return `CREATE OR REPLACE TEMP TABLE ${e} AS SELECT * FROM read_x12(?, table_name := '${t}'${a2(r)}${i})`;
}
var s2 = (e) => `DROP TABLE IF EXISTS ${n2(e)}`, c2 = (e) => `SELECT table_name, column_name, parent FROM (SELECT *, row_number() OVER () AS ordinal FROM oxedi_schema(version := ?${a2(e)})) AS listed ORDER BY ordinal`, l2 = "SELECT c.table_name, c.column_name, c.data_type, t.estimated_size FROM duckdb_columns() AS c LEFT JOIN duckdb_tables() AS t USING (database_name, schema_name, table_name) WHERE c.database_name = 'temp' ORDER BY c.table_name, c.column_index", u2 = /^[A-Za-z0-9][A-Za-z0-9_]*$/, d2 = "*";
function f2(e, { handle: t, mask: n, named: r }) {
	let i = n.kind === "masked" ? `, mask_key := ${t2.key(n.key).sql()}` : "";
	return `read_x12(${t2.handle(t).sql()}, table_name := '${e}'${a2(r)}${i})`;
}
var p2 = (e, t) => `CREATE OR REPLACE TEMP VIEW "${e}" AS SELECT * FROM ${f2(e, t)}`, m2 = {
	references: /* @__PURE__ */ new Map(),
	counts: /* @__PURE__ */ new Map(),
	unavailable: []
};
async function h2(e) {
	try {
		return await e();
	} catch (e) {
		if (e instanceof tv && e.failure === "data-refused") return {
			kind: "refused",
			reason: e.reason
		};
		throw e;
	}
}
var g2 = (e) => e == null ? { kind: "none" } : {
	kind: "count",
	rows: e
};
function _2({ columns: e, rows: t }, { references: n, counts: r, unavailable: i }) {
	let a = /* @__PURE__ */ new Map();
	for (let n of t) {
		let t = new vy("the schema", e, n), i = t.text("table_name"), o = a.get(i) ?? {
			rows: g2(r.get(i) ?? t.countOrNull("estimated_size")),
			columns: []
		};
		o.columns.push({
			name: t.text("column_name"),
			type: t.text("data_type")
		}), a.set(i, o);
	}
	return {
		tables: [...a].map(([e, t]) => ({
			name: e,
			...t,
			references: n.get(e) ?? []
		})),
		unavailable: i
	};
}
function v2({ columns: e, rows: t }) {
	let n = /* @__PURE__ */ new Map();
	for (let r of t) {
		let t = new vy("the tables of read_x12", e, r), [i, a] = [t.text("table_name"), t.textOrNull("parent")];
		if (!u2.test(i)) continue;
		let o = n.get(i) ?? [];
		a !== null && o.push({
			column: t.text("column_name"),
			table: a
		}), n.set(i, o);
	}
	return n;
}
var y2 = class {
	#e;
	#t;
	#n;
	#r;
	#i;
	#a = /* @__PURE__ */ new Set();
	#o = "not yet";
	constructor(e, t, n, r) {
		this.#e = e, this.#t = { run: (t, n) => e.runFree(t, n) }, this.#n = t, this.#r = n, this.#i = r;
	}
	async schema() {
		this.#i("the tables were not listed");
		let e = await this.#s(), t = _2(await this.#t.run(l2, []), e);
		return this.#i("the tables were not listed"), t;
	}
	freeQuery(e) {
		this.#i("the statement was not run");
		let t = !1, n = {
			answer: Promise.resolve({ kind: "cancelled" }),
			cancel: () => void 0
		};
		return {
			answer: this.#s().then(async () => t ? { kind: "cancelled" } : (n = this.#e.send(e, Cy), n.answer)),
			cancel: () => {
				t = !0, n.cancel();
			}
		};
	}
	async drop() {
		this.#o !== "not yet" && await this.#o.catch(() => m2);
		for (let e of this.#a) await this.#t.run(`DROP VIEW IF EXISTS temp."${e}"`, []);
		this.#a.clear();
	}
	#s() {
		return this.#o === "not yet" && (this.#o = this.#c()), this.#o;
	}
	async #c() {
		let e = v2(await this.#t.run(c2(this.#n.named), [this.#r]));
		for (let t of e.keys()) this.#i("the views were not made"), await this.#t.run(p2(t, this.#n), []), this.#a.add(t);
		let t = (await this.#l()).filter((t) => e.has(t)), n = await this.#u(t), r = [];
		for (let i of e.keys()) {
			this.#i("the views were not made");
			let e = t.includes(i) ? n : await this.#d(i);
			e.kind === "refused" && r.push({
				name: i,
				reason: e.reason
			});
		}
		return {
			references: e,
			counts: n.kind === "counted" ? n.counts : /* @__PURE__ */ new Map(),
			unavailable: r
		};
	}
	async #l() {
		let { columns: e, rows: t } = await this.#t.run(`DESCRIBE SELECT unnest(tables) FROM ${f2(d2, this.#n)}`, []);
		return t.map((t) => new vy("the tables in *", e, t).text("column_name"));
	}
	async #u(e) {
		if (e.length === 0) return {
			kind: "counted",
			counts: /* @__PURE__ */ new Map()
		};
		let t = e.map((e) => `len(tables."${e}") AS "${e}"`).join(", ");
		return h2(async () => {
			let { columns: n, rows: r } = await this.#t.run(`SELECT ${t} FROM ${f2(d2, this.#n)}`, []), i = new vy("the rows of each table", n, r[0] ?? []);
			return {
				kind: "counted",
				counts: new Map(r.length === 0 ? [] : e.map((e) => [e, i.count(e)]))
			};
		});
	}
	#d(e) {
		return h2(async () => (await this.#t.run(`SELECT 1 FROM ${f2(e, this.#n)} LIMIT 1`, []), { kind: "readable" }));
	}
}, b2 = "oxedi_diagnostics", x2 = "diagnostics", S2 = [
	1,
	2,
	3
], C2 = `SELECT level, kind, rule, segment, element, component, path, datum, origin, code FROM ${n2(b2)} ORDER BY rowid`;
function w2(e) {
	let t = e.count("level"), n = S2.find((e) => e === t);
	if (n === void 0) throw new fy(x2, "column \"level\"", String(t), "a SNIP level 1, 2 or 3");
	return n;
}
function T2(e) {
	let [t, n, r] = [
		e.countOrNull("segment"),
		e.countOrNull("element"),
		e.countOrNull("component")
	];
	if (t === null) return { kind: "file" };
	if (n === null && r !== null) throw new fy(x2, "column \"component\"", "a position without an element", "NULL when the element is");
	return n === null ? {
		kind: "segment",
		segment: t
	} : r === null ? {
		kind: "element",
		segment: t,
		element: n
	} : {
		kind: "component",
		segment: t,
		element: n,
		component: r
	};
}
function E2(e) {
	return e === "" ? [] : e.split("/").map((t) => {
		let n = t.lastIndexOf("#"), r = Number(t.slice(n + 1));
		if (n <= 0 || !Number.isSafeInteger(r) || r < 1) throw new fy(x2, "column \"path\"", JSON.stringify(e), "loops written name#ordinal joined by /");
		return {
			name: t.slice(0, n),
			ordinal: r
		};
	});
}
function e4({ columns: e, rows: t }) {
	return t.map((t) => {
		let n = new vy(x2, e, t), r = n.textOrNull("code");
		return {
			level: w2(n),
			kind: n.text("kind"),
			rule: n.text("rule"),
			place: T2(n),
			path: E2(n.text("path")),
			datum: n.text("datum"),
			origin: n.text("origin"),
			code: r === null ? { kind: "none" } : {
				kind: "code",
				code: r
			}
		};
	});
}
var t4 = {
	name: b2,
	from: "diagnostics",
	refused: "unavailable",
	open: async ({ count: e, queries: t, guard: n }) => ({
		count: e,
		rows: async () => {
			if (e.kind === "unavailable") return e;
			n("the diagnostics were not read");
			let r = await t.run(C2, []);
			return n("the diagnostics were not read"), {
				kind: "read",
				value: e4(r)
			};
		}
	})
}, n4 = "segment rows", r4 = "oxedi_segments", i4 = `SELECT * FROM ${n2(r4)} WHERE segment >= ? ORDER BY segment LIMIT ?`, a4 = new TextDecoder("utf-8", { fatal: !0 }), o4 = (e) => `\\x${e.toString(16).padStart(2, "0")}`, s4 = (e) => e.replace(/[\x00-\x08\x0a-\x1f\x7f]/g, (e) => o4(e.charCodeAt(0)));
function c4(e) {
	try {
		return s4(a4.decode(e));
	} catch {
		return Array.from(e, (e) => e >= 32 && e < 127 ? String.fromCharCode(e) : o4(e)).join("");
	}
}
function l4(e) {
	let t = 0;
	for (; t < e.length && (e[t] === 10 || e[t] === 13);) t += 1;
	return c4(e.subarray(t));
}
var u4 = {
	shown: (e) => ({
		kind: "shown",
		text: l4(e.bytes("raw"))
	}),
	masked: () => ({ kind: "hidden" })
};
function d4({ columns: e, rows: t }, n) {
	return t.map((t) => {
		let r = new vy(n4, e, t);
		return {
			segment: r.count("segment"),
			id: function(e) {
				let t = e.textOrNull("id");
				return t === null ? { kind: "unnamed" } : {
					kind: "named",
					id: t
				};
			}(r),
			text: u4[n](r)
		};
	});
}
async function f4(e, t, { first: n, limit: r }) {
	if (![n, r].every((e) => Number.isSafeInteger(e) && e >= 0)) throw RangeError(`${n4}: the range from ${n}, ${r} long, is not two whole numbers from 0 · ask for a range of whole numbers`);
	return d4(await e.run(i4, [n, r]), t);
}
var p4 = {
	name: r4,
	from: "segments",
	refused: "unavailable",
	open: async ({ count: e, queries: t, mask: n, guard: r }) => ({
		count: e,
		rows: async (e) => {
			r("the segments were not read");
			let i = await f4(t, n, e);
			return r("the segments were not read"), i;
		}
	})
}, m4 = "oxedi_edges", h4 = "loops", g4 = `SELECT s.loop AS name, s.loop_ordinal AS ordinal, min(s.segment) AS first, max(s.segment) AS last,
  e.parent_loop, e.parent_ordinal
FROM ${n2(p4.name)} s LEFT JOIN ${n2(m4)} e ON e.child_loop = s.loop AND e.child_ordinal = s.loop_ordinal
WHERE s.loop IS NOT NULL
GROUP BY s.loop, s.loop_ordinal, e.parent_loop, e.parent_ordinal
ORDER BY first, last DESC`, _4 = (e, t) => `${e}#${t}`;
function v4({ columns: e, rows: t }) {
	let n = /* @__PURE__ */ new Map(), r = [];
	for (let i of t) {
		let t = new vy(h4, e, i), [a, o, s, c] = [
			t.text("name"),
			t.count("ordinal"),
			t.textOrNull("parent_loop"),
			t.countOrNull("parent_ordinal")
		], l = s === null || c === null ? void 0 : n.get(_4(s, c));
		if (s !== null && l === void 0) throw new fy(h4, `loop ${_4(a, o)}`, `before its parent ${s}`, "after it");
		let u = l === void 0 ? { kind: "root" } : {
			kind: "loop",
			index: l
		}, d = l === void 0 ? 0 : (r[l]?.depth ?? 0) + 1;
		n.set(_4(a, o), r.length), r.push({
			name: a,
			ordinal: o,
			depth: d,
			parent: u,
			first: t.count("first"),
			last: t.count("last")
		});
	}
	let i = r.map((e) => e.last);
	for (let e = r.length - 1; e >= 0; --e) {
		let t = r[e]?.parent;
		t?.kind === "loop" && (i[t.index] = Math.max(i[t.index] ?? 0, i[e] ?? 0));
	}
	return r.map((e, t) => ({
		...e,
		last: i[t] ?? e.last
	}));
}
var y4 = {
	name: m4,
	from: "edges",
	refused: "unavailable",
	open: async ({ count: e, queries: t, guard: n }) => ({ loops: async () => {
		if (e.kind === "unavailable") return e;
		n("the loops were not read");
		let r = await t.run(g4, []);
		return n("the loops were not read"), {
			kind: "read",
			value: v4(r)
		};
	} })
}, b4 = "segment detail", x4 = [
	"id",
	"simple",
	"composite",
	"component"
], S4 = (e) => `FROM read_x12(?, table_name := 'elements'${e}, segment_range := {'first': ?::BIGINT, 'count': ?::BIGINT}) e
JOIN ${n2(p4.name)} s USING (segment) WHERE list_contains(CAST(string_split(?, ',') AS BIGINT[]), e.segment)
ORDER BY e.segment, e.element NULLS FIRST, e.repetition NULLS FIRST, e.component NULLS FIRST`, C4 = `SELECT e.segment, e.kind, e.element, e.component, e.start, e."end", e.name, s.start AS segment_start, s.raw ${S4("")}`, w4 = `SELECT e.segment, e.kind, e.element, e.component, e.name, s.id ${S4(", mask_key := ?")}`;
function T4(e) {
	let t = e.text("kind"), n = x4.find((e) => e === t);
	if (n === void 0) throw new fy(b4, "column \"kind\"", JSON.stringify(t), "id, simple, composite or component");
	let r = e.textOrNull("name");
	return {
		kind: n,
		element: e.countOrNull("element"),
		component: e.countOrNull("component"),
		name: r === null ? { kind: "not-given" } : {
			kind: "named",
			name: r
		},
		row: e
	};
}
function E4(e) {
	let [t, ...n] = e;
	if (t?.kind !== "id") throw new fy(b4, "the first row", t === void 0 ? "missing" : t.kind, "the id row");
	let r = [];
	for (let e of n) {
		let t = r.at(-1);
		if (e.kind === "component" && t?.part.kind === "composite" && e.element === t.position) t.components.push(e);
		else if ((e.kind === "simple" || e.kind === "composite") && e.element !== null) r.push({
			part: e,
			position: e.element,
			components: []
		});
		else throw new fy(b4, `a ${e.kind} row at element ${String(e.element)}`, "out of place", "an element, or a component after its composite");
	}
	return {
		id: t,
		elements: r
	};
}
var e3 = class {
	text = "";
	#e;
	#t;
	constructor(e, t) {
		this.#e = e, this.#t = t;
	}
	take(e, t) {
		if (e < this.#t || t < e || t - this.#t > this.#e.length) throw new fy(b4, `bytes ${e} to ${t}`, "outside the segment", "offsets inside its raw bytes");
		let n = this.text.length;
		return this.text += c4(this.#e.subarray(e - this.#t, t - this.#t)), {
			start: n,
			end: this.text.length
		};
	}
};
function t3(e, t, n) {
	let { id: r, elements: i } = E4(t), a = new e3(r.row.bytes("raw"), r.row.count("segment_start")), o = a.take(r.row.count("start"), r.row.count("end")), s = r.row.count("end"), c = i.map(({ part: e, position: t, components: n }) => {
		a.take(s, e.row.count("start"));
		let r = a.text.length, i = e.kind === "simple" ? [e] : n, o = e.row.count("start"), c = i.map((e, t) => {
			a.take(o, e.row.count("start"));
			let n = a.take(e.row.count("start"), e.row.count("end"));
			return o = e.row.count("end"), {
				position: t + 1,
				name: e.name,
				value: a.text.slice(n.start, n.end),
				...n
			};
		});
		return s = e.row.count("end"), a.take(o, s), {
			position: t,
			name: e.name,
			components: c,
			start: r,
			end: a.text.length
		};
	}), l = a.text.slice(o.start, o.end);
	return {
		kind: "shown",
		segment: e,
		id: l === "" ? { kind: "unnamed" } : {
			kind: "named",
			id: l
		},
		line: a.text,
		delimiters: n,
		elements: c
	};
}
function n3(e, t) {
	let { id: n, elements: r } = E4(t), i = n.row.textOrNull("id"), a = r.map(({ part: e, position: t, components: n }) => ({
		position: t,
		name: e.name,
		components: (e.kind === "simple" ? [e] : n).map((e, t) => ({
			position: t + 1,
			name: e.name
		}))
	}));
	return {
		kind: "hidden",
		segment: e,
		id: i === null ? { kind: "unnamed" } : {
			kind: "named",
			id: i
		},
		elements: a
	};
}
function r3(e, { columns: t, rows: n }, r, i) {
	if (n.length === 0) return {
		kind: "unavailable",
		segment: e,
		reason: `segment ${e} has no text, so the engine gives it no element`
	};
	let a = n.map((e) => T4(new vy(b4, t, e)));
	return r === "masked" ? n3(e, a) : t3(e, a, i);
}
function i3({ columns: e, rows: t }) {
	let n = /* @__PURE__ */ new Map();
	for (let r of t) {
		let t = new vy(b4, e, r).count("segment"), i = n.get(t);
		i === void 0 ? n.set(t, [r]) : i.push(r);
	}
	return new Map([...n].map(([t, n]) => [t, {
		columns: e,
		rows: n
	}]));
}
var a3 = {
	from: "elements",
	open: ({ handle: e, mask: t, queries: n, guard: r, delimiters: i }) => {
		let a = async (a) => {
			if (a.length === 0) return [];
			r("the segments were not read");
			let { sql: o, params: s } = function(e, t, n) {
				let [r, i] = [Math.min(...n), Math.max(...n)], a = [
					r,
					i - r + 1,
					n.join(",")
				];
				return t.kind === "masked" ? {
					sql: w4,
					params: [
						e,
						t.key.sqlValue(),
						...a
					]
				} : {
					sql: C4,
					params: [e, ...a]
				};
			}(e, t, a);
			try {
				let e = i3(await n.run(o, s));
				return r("the segments were not read"), a.map((n) => r3(n, e.get(n) ?? {
					columns: [],
					rows: []
				}, t.kind, i));
			} catch (e) {
				if (!(e instanceof tv && e.failure === "data-refused")) throw e;
				return a.map((t) => ({
					kind: "unavailable",
					segment: t,
					reason: e.reason
				}));
			}
		};
		return {
			details: a,
			detail: async (e) => (await a([e]))[0] ?? {
				kind: "unavailable",
				segment: e,
				reason: `segment ${e} was not read`
			}
		};
	}
}, o3 = "oxedi_file", s3 = yy("file summary", `SELECT spec_version, transaction_set, segments, bytes, element, component, segment, repetition, guide FROM ${n2(o3)}`, (e) => ({
	specVersion: e.text("spec_version"),
	transactionSet: e.text("transaction_set"),
	segments: e.count("segments"),
	bytes: e.count("bytes"),
	elementDelimiter: e.text("element"),
	componentDelimiter: e.text("component"),
	segmentTerminator: e.text("segment"),
	repetitionDelimiter: e.textOrNull("repetition"),
	guide: e.text("guide")
})), c3 = {
	name: o3,
	from: "file",
	refused: "fails-the-load",
	open: ({ queries: e }) => by(e, s3)
}, l3 = class {
	#e;
	#t;
	#n = /* @__PURE__ */ new Set();
	#r = [];
	constructor(e, t) {
		this.#e = e, this.#t = t;
	}
	async build(e, t, n) {
		let r = Sy(n), i = await this.#a(c3, {
			handle: e,
			mask: t,
			named: r2
		}, r), a = {
			handle: e,
			mask: t,
			named: i2(i.transactionSet, i.guide)
		}, o = await this.#a(p4, a, r), s = await this.#a(t4, a, r), c = await this.#a(y4, a, r), l = {
			element: i.elementDelimiter,
			component: i.componentDelimiter,
			terminator: i.segmentTerminator
		}, u = a3.open({
			handle: e,
			mask: t,
			queries: this.#e,
			guard: r,
			delimiters: l
		});
		await this.#i();
		let d = new y2(this.#t, a, i.specVersion, r);
		return this.#r = [d], {
			facts: {
				summary: i,
				segments: o.count,
				diagnostics: s.count
			},
			repository: {
				segments: o.rows,
				loops: c.loops,
				segmentDetail: u.detail,
				segmentDetails: u.details,
				diagnostics: s.rows,
				freeQuery: (e) => d.freeQuery(e),
				schema: () => d.schema()
			}
		};
	}
	async drop() {
		for (let e of this.#n) await this.#s(e);
		await this.#i();
	}
	async #i() {
		for (let e of this.#r) await e.drop();
		this.#r = [];
	}
	async #a(e, t, n) {
		let r = await this.#o(e, t);
		return e.open({
			count: r,
			queries: this.#e,
			mask: t.mask.kind,
			guard: n
		});
	}
	async #o(e, { handle: t, mask: n, named: r }) {
		let i = yy(`${e.name} build`, o2(e, n.kind, r), (e) => e.count("Count"));
		try {
			let r = await by(this.#e, i, n.kind === "masked" ? [t, n.key.sqlValue()] : [t]);
			return this.#n.add(e.name), {
				kind: "read",
				value: r
			};
		} catch (t) {
			if (!(t instanceof tv && t.failure === "data-refused" && e.refused === "unavailable")) throw t;
			return this.#n.has(e.name) && await this.#s(e.name), {
				kind: "unavailable",
				reason: t.reason
			};
		}
	}
	async #s(e) {
		await this.#e.run(s2(e), []), this.#n.delete(e);
	}
}, u3 = (e) => e.kind === "loaded" ? [e.handle] : [], d3 = ({ name: e, size: t, mask: n }, r, i) => ({
	kind: "loading",
	name: e,
	size: t,
	mask: n,
	work: i(r, n)
});
function f3(e, t, n, r) {
	let i = {
		name: e,
		size: t.size,
		mask: n
	};
	return i.size > 20971520 ? {
		...i,
		kind: "too-large",
		file: t
	} : d3(i, {
		kind: "file",
		file: t
	}, r);
}
function p3(e, t, n) {
	return e.mask.kind === t.kind ? e : e.kind === "loaded" ? d3({
		...e,
		mask: t
	}, {
		kind: "registered",
		handle: e.handle
	}, n) : {
		...e,
		mask: t
	};
}
function m3(e, { work: t, reading: n }, r) {
	if (!dv(e, t)) return {
		phase: e,
		release: [n.handle]
	};
	if (n.file.mask !== e.mask.kind) return uv(d3(e, {
		kind: "registered",
		handle: n.handle
	}, r));
	let { handle: i, lease: a, file: o } = n;
	return uv({
		kind: "loaded",
		name: e.name,
		size: e.size,
		mask: e.mask,
		handle: i,
		lease: a,
		file: o
	});
}
function h3(e, t, n) {
	switch (t.kind) {
		case "open": return {
			phase: f3(t.name, t.file, e.mask, n),
			release: u3(e)
		};
		case "confirm": return uv(e.kind === "too-large" ? d3(e, {
			kind: "file",
			file: e.file
		}, n) : e);
		case "cancel": return uv(e.kind === "too-large" ? {
			kind: "empty",
			mask: e.mask
		} : e);
		case "mask-on": return uv(p3(e, {
			kind: "masked",
			key: t.key
		}, n));
		case "mask-off": return uv(p3(e, { kind: "shown" }, n));
		case "loaded": return m3(e, t, n);
		case "failed": return uv(dv(e, t.work) ? {
			kind: "failed",
			mask: e.mask,
			error: t.error
		} : e);
		case "close": return {
			phase: {
				kind: "empty",
				mask: e.mask
			},
			release: u3(e)
		};
	}
}
function g3(e) {
	let t = e.mask.kind;
	switch (e.kind) {
		case "empty": return {
			kind: e.kind,
			mask: t
		};
		case "too-large":
		case "loading": return {
			kind: e.kind,
			name: e.name,
			size: e.size,
			mask: t
		};
		case "loaded": return {
			kind: e.kind,
			name: e.name,
			size: e.size,
			mask: t,
			file: e.file
		};
		case "failed": return {
			kind: e.kind,
			mask: t,
			message: e.error.message
		};
	}
}
// src/engine/file/session.ts
var _3 = (e) => e instanceof Error ? e : new lv("the file was not loaded", nv(e), "reload the page, and report it when it persists"), v3 = "a file registered with the engine", y3 = "the viewer's tables of a file", b3 = (e) => e.arrayBuffer().then((e) => new Uint8Array(e), (e) => {
	throw new lv("the file was not read", nv(e), "choose it again: it may have moved or changed since");
}), x3 = class {
	#e = dy.random();
	#t;
	#n;
	#r;
	#i;
	#a = Promise.resolve();
	constructor(e, t, n, r = "masked") {
		this.#t = e, this.#n = t, this.#r = n;
		let i = r === "masked" ? {
			kind: "masked",
			key: this.#e
		} : { kind: "shown" };
		this.#i = new mv({
			kind: "empty",
			mask: i
		}, {
			transition: (e, t) => h3(e, t, this.#d),
			project: g3,
			release: (t) => e.release(t),
			releases: v3,
			releaseFailed: n
		});
	}
	subscribe(e) {
		return this.#i.subscribe(e);
	}
	async open(e, t) {
		let n = this.#s();
		await this.#u({
			kind: "open",
			name: e,
			file: t
		}), await n;
	}
	confirm() {
		return this.#u({ kind: "confirm" });
	}
	cancel() {
		return this.#u({ kind: "cancel" });
	}
	mask() {
		return this.#u({
			kind: "mask-on",
			key: this.#e
		});
	}
	unmask() {
		return this.#u({ kind: "mask-off" });
	}
	async close() {
		let e = this.#s();
		await this.#u({ kind: "close" }), await e;
	}
	#o(e) {
		let t = this.#a.then(e);
		return this.#a = t.catch(() => void 0), t;
	}
	#s() {
		return this.#o(() => this.#n.drop()).catch(this.#l);
	}
	#c(e) {
		let t = this.#i.phase;
		return t.kind === "loaded" && t.lease === e;
	}
	#l = (e) => this.#r(pv(y3, e));
	async #u(e) {
		await this.#i.send(e), await this.#i.settled();
	}
	#d = (e, t) => {
		let n = this.#o(() => this.#f(e, t));
		return this.#i.track(n, (e) => ({
			kind: "loaded",
			work: n,
			reading: e
		}), (e) => ({
			kind: "failed",
			work: n,
			error: _3(e)
		}));
	};
	async #f(e, t) {
		let n = e.kind === "file" ? await this.#t.register(await b3(e.file)) : e.handle;
		try {
			let e = Symbol("load"), { facts: r, repository: i } = await this.#n.build(n, t, () => this.#c(e));
			return {
				handle: n,
				lease: e,
				file: Object.freeze({
					facts: r,
					mask: t.kind,
					repository: i
				})
			};
		} catch (e) {
			throw await this.#n.drop().catch(this.#l), await this.#t.release(n).catch((e) => this.#r(pv(v3, e))), e;
		}
	}
};
// src/oxedi-viewer/base.ts
function S3(e, t) {
	if (e === null) return { kind: "absent" };
	try {
		return {
			kind: "urls",
			urls: cy(e, t)
		};
	} catch (e) {
		if (e instanceof oy) return {
			kind: "refused",
			message: e.message
		};
		throw e;
	}
}
// src/oxedi-viewer/duckdb-ports.ts
var C3 = (e, t) => {
	let n = new iy(e, t);
	return {
		tables: new l3(n, n),
		files: n,
		lifecycle: n
	};
}, w3 = class {
	#e;
	#t = /* @__PURE__ */ new Set();
	#n = { kind: "none" };
	#r = { kind: "idle" };
	constructor(e) {
		this.#e = e;
	}
	subscribe(e) {
		return this.#t.add(e), e(this.#r), () => this.#t.delete(e);
	}
	async start() {
		await this.#i().lifecycle.start();
	}
	async stop() {
		let e = this.#n;
		if (e.kind !== "none") {
			this.#n = { kind: "none" };
			try {
				await e.ports.lifecycle.stop();
			} finally {
				e.unsubscribe();
			}
		}
	}
	async build(e, t, n) {
		return this.#i().tables.build(e, t, n);
	}
	async drop() {
		this.#n.kind === "built" && await this.#n.ports.tables.drop();
	}
	async register(e) {
		let t = this.#i();
		return await t.lifecycle.start(), t.files.register(e);
	}
	async release(e) {
		this.#n.kind === "built" && await this.#n.ports.files.release(e);
	}
	#i() {
		if (this.#n.kind === "built") return this.#n.ports;
		let e = this.#e(), t = e.lifecycle.subscribe((e) => this.#a(e));
		return this.#n = {
			kind: "built",
			ports: e,
			unsubscribe: t
		}, e;
	}
	#a(e) {
		this.#r = e;
		for (let t of this.#t) t(e);
	}
}, T3 = [
	"primary",
	"secondary",
	"quiet",
	"inline"
], E3 = [
	"md",
	"sm",
	"xs"
], e6 = [
	"button",
	"submit",
	"reset"
];
function t6(e) {
	return [...e.childNodes].some((e) => e instanceof Element ? !e.hasAttribute("slot") : e instanceof Text && e.data.trim() !== "");
}
var n6 = class extends _ {
	static properties = {
		variant: { reflect: !0 },
		size: { reflect: !0 },
		type: { reflect: !0 },
		label: {},
		disabled: {
			type: Boolean,
			reflect: !0
		},
		toggle: {
			type: Boolean,
			reflect: !0
		},
		pressed: {
			type: Boolean,
			reflect: !0
		}
	};
	static shadowRootOptions = {
		..._.shadowRootOptions,
		delegatesFocus: !0
	};
	static formAssociated = !0;
	static styles = a(":host{--ox-button-fg:var(--ox-text);--ox-button-bg:var(--ox-surface-1);--ox-button-edge:var(--ox-line-strong);--ox-button-hover-fg:var(--ox-text);--ox-button-hover-bg:var(--ox-surface-2);--ox-button-pressed-bg:var(--ox-mark);--ox-button-pressed-edge:var(--ox-accent);--ox-button-disabled-bg:var(--ox-surface-2);--ox-button-disabled-edge:var(--ox-line);--ox-button-weight:var(--ox-weight-medium);max-width:100%;display:inline-block}:host([hidden]){display:none}:host([variant=primary]){--ox-button-fg:var(--ox-on-accent);--ox-button-bg:var(--ox-accent);--ox-button-edge:var(--ox-accent);--ox-button-hover-fg:var(--ox-on-accent);--ox-button-hover-bg:color-mix(in srgb, var(--ox-accent) 88%, var(--ox-text));--ox-button-pressed-bg:color-mix(in srgb, var(--ox-accent) 70%, var(--ox-text))}:host([variant=quiet]){--ox-button-fg:var(--ox-text-muted);--ox-button-weight:var(--ox-weight-regular);--ox-button-bg:transparent;--ox-button-edge:transparent;--ox-button-pressed-bg:var(--ox-surface-2);--ox-button-pressed-edge:transparent;--ox-button-disabled-bg:transparent;--ox-button-disabled-edge:transparent}:host([variant=inline]){--ox-button-fg:var(--ox-accent);--ox-button-bg:transparent;--ox-button-hover-bg:transparent;--ox-button-disabled-bg:transparent}button{justify-content:center;align-items:center;gap:var(--ox-space-1-5);max-width:100%;height:var(--ox-control-h-md);padding:0 var(--ox-space-3);border:1px solid var(--ox-button-edge);border-radius:var(--ox-radius-lg);background:var(--ox-button-bg);color:var(--ox-button-fg);font-family:var(--ox-font-sans);font-size:var(--ox-text-control);font-weight:var(--ox-button-weight);white-space:nowrap;cursor:pointer;margin:0;display:inline-flex}::slotted([slot=icon]){flex:none}[part=label]{text-overflow:ellipsis;min-width:0;overflow:hidden}:host([size=sm]) button{height:var(--ox-control-h-sm)}:host([size=xs]) button{height:var(--ox-control-h-xs);padding:0 var(--ox-space-2);border-radius:var(--ox-radius-md);font-size:var(--ox-text-sm)}:host button.icon-only{aspect-ratio:1;padding:0}.icon-only [part=label]{display:none}:host([variant=inline]) button{border-radius:var(--ox-radius-sm);height:auto;font:inherit;text-underline-offset:2px;border:0;padding:0;text-decoration:underline}button:hover:not(:disabled){background:var(--ox-button-hover-bg);color:var(--ox-button-hover-fg)}button:active:not(:disabled),:host([toggle][pressed]) button:not(:disabled){border-color:var(--ox-button-pressed-edge);background:var(--ox-button-pressed-bg);color:var(--ox-button-hover-fg)}:host([toggle][pressed]) button{font-weight:var(--ox-weight-strong)}button:focus-visible{outline:2px solid var(--ox-focus-ring);outline-offset:1px}button:disabled{border-color:var(--ox-button-disabled-edge);background:var(--ox-button-disabled-bg);color:var(--ox-text-faint);cursor:default}@media (forced-colors:active){:host([toggle][pressed]) button:not(:disabled){color:highlighttext;forced-color-adjust:none;background:highlight;border-color:highlight}button:disabled{color:graytext;border-color:graytext}}");
	internals;
	iconOnly = !1;
	unnamed = new St("<ox-button> shows only an icon and has no name: set its label, as label=\"Zoom in\"");
	constructor() {
		super(), this.variant = "secondary", this.size = "md", this.type = "button", this.label = "", this.disabled = !1, this.toggle = !1, this.pressed = !1, this.internals = this.attachInternals(), this.addEventListener("click", (e) => this.blockWhileDisabled(e), { capture: !0 }), this.addEventListener("click", (e) => this.submitOrReset(e));
	}
	blockWhileDisabled(e) {
		this.disabled && (e.preventDefault(), e.stopImmediatePropagation());
	}
	submitOrReset(e) {
		let t = this.internals.form;
		t === null || e.defaultPrevented || (this.type === "submit" ? t.requestSubmit() : this.type === "reset" && t.reset());
	}
	willUpdate() {
		this.variant = xt(this.variant, T3, "secondary"), this.size = xt(this.size, E3, "md"), this.type = xt(this.type, e6, "button"), this.iconOnly = !t6(this);
	}
	updated() {
		this.unnamed.check(this.iconOnly && this.label === "");
	}
	render() {
		let e = this.label === "" ? g : this.label;
		return h`<button
      part="button"
      type="button"
      class=${this.iconOnly ? "icon-only" : ""}
      ?disabled=${this.disabled}
      aria-pressed=${this.toggle ? String(this.pressed) : g}
      aria-label=${e}
      title=${this.iconOnly ? e : g}
    >
      <slot name="icon"></slot><span part="label"
        ><slot @slotchange=${() => this.requestUpdate()}></slot
      ></span>
    </button>`;
	}
};
customElements.get("ox-button") || customElements.define("ox-button", n6);
// src/components/ox-choice-group/ox-choice-group.ts
var r6 = class extends _ {
	static properties = {
		choices: { attribute: !1 },
		value: { reflect: !0 },
		label: {}
	};
	static styles = a(":host{display:inline-block}[part=group]{border:1px solid var(--ox-line-strong);border-radius:var(--ox-radius-lg);background:var(--ox-surface-1);gap:2px;padding:2px;display:inline-flex}[part=choice]{height:24px;padding:0 var(--ox-space-2);border-radius:var(--ox-radius-md);color:var(--ox-text-muted);font:inherit;font-size:var(--ox-text-sm);cursor:pointer;background:0 0;border:0;align-items:center;display:inline-flex}[part=choice]:hover{color:var(--ox-text)}[part=choice][aria-checked=true]{background:var(--ox-surface-2);color:var(--ox-text);font-weight:var(--ox-weight-strong)}[part=choice]:focus-visible{outline:2px solid var(--ox-focus-ring);outline-offset:1px}");
	unnamed = new St("<ox-choice-group> has no label: name the choice, as label=\"Show\"");
	constructor() {
		super(), this.choices = [], this.value = "", this.label = "";
	}
	willUpdate() {
		this.choices.some((e) => e.value === this.value) || (this.value = this.choices[0]?.value ?? "");
	}
	updated() {
		this.unnamed.check(this.label === "");
	}
	render() {
		return h`<div part="group" role="radiogroup" aria-label=${this.label} @keydown=${this.keyed}>
      ${this.choices.map((e) => {
			let t = e.value === this.value;
			return h`<button part="choice" role="radio" aria-checked=${String(t)} tabindex=${t ? 0 : -1} @click=${() => this.choose(e.value)}>
          ${e.label}
        </button>`;
		})}
    </div>`;
	}
	keyed = (e) => {
		let t = this.choices.findIndex((e) => e.value === this.value), n = this.choices.length - 1, r = (/* @__PURE__ */ new Map([
			["ArrowRight", t + 1],
			["ArrowDown", t + 1],
			["ArrowLeft", t - 1],
			["ArrowUp", t - 1],
			["Home", 0],
			["End", n]
		])).get(e.key);
		if (r === void 0 || n < 0) return;
		e.preventDefault();
		let i = this.choices[(r + this.choices.length) % this.choices.length];
		i !== void 0 && (this.choose(i.value), this.updateComplete.then(() => this.shadowRoot?.querySelector("[aria-checked=\"true\"]")?.focus()));
	};
	choose(e) {
		e !== this.value && (this.value = e, this.dispatchEvent(new CustomEvent("oxedi-choice", {
			detail: { value: e },
			bubbles: !0,
			composed: !0
		})));
	}
};
customElements.get("ox-choice-group") || customElements.define("ox-choice-group", r6);
// src/oxedi-viewer/selection.ts
var i6 = { kind: "none" }, a6 = (e, t) => Number.isSafeInteger(e) && e >= t;
function o6(e) {
	switch (e.kind) {
		case "none": return !0;
		case "segment": return a6(e.segment, 0);
		case "element": return a6(e.segment, 0) && a6(e.element, 1);
		case "component": return a6(e.segment, 0) && a6(e.element, 1) && a6(e.component, 1);
	}
}
function s6(e, t) {
	switch (t.kind) {
		case "select": return o6(t.selection) ? t.selection : e;
		case "file-closed": return i6;
		case "mask-changed":
		case "tab-changed": return e;
	}
}
function c6(e) {
	switch (e.kind) {
		case "none": return "no segment selected";
		case "segment": return `segment ${e.segment}`;
		case "element": return `segment ${e.segment}, element ${e.element}`;
		case "component": return `segment ${e.segment}, element ${e.element}, component ${e.component}`;
	}
}
var l6 = (e) => new CustomEvent("oxedi-select", {
	detail: { selection: e },
	bubbles: !0
}), u6 = { kind: "none" }, d6 = (e) => "repository" in e, f6 = (e) => ({
	kind: "read",
	text: e
}), p6 = (e, t, n) => e.kind === "read" ? t(e.value) : n(e.reason), m6 = (e) => p6(e, (e) => f6(String(e)), (e) => ({
	kind: "unavailable",
	reason: e
})), h6 = { kind: "none" }, g6 = (e, t) => p6(e, (e) => ({
	kind: "count",
	count: e,
	unit: t
}), () => h6), _6 = class {
	#e = /* @__PURE__ */ new Map();
	text(e) {
		let t = this.#e.get(e);
		return t === void 0 ? { kind: "none" } : {
			kind: "kept",
			text: t
		};
	}
	keep(e, t) {
		this.#e.set(e, t);
	}
}, v6 = (e) => `${e.elementDelimiter} ${e.componentDelimiter} ${e.segmentTerminator} ${e.repetitionDelimiter ?? "none"}`;
function y6({ summary: e, segments: t, diagnostics: n }) {
	return [
		{
			label: "Transaction set",
			shown: f6(e.transactionSet)
		},
		{
			label: "Version",
			shown: f6(e.specVersion)
		},
		{
			label: "Segments",
			shown: f6(String(e.segments))
		},
		{
			label: "Bytes",
			shown: f6(String(e.bytes))
		},
		{
			label: "Delimiters",
			shown: f6(v6(e))
		},
		{
			label: "Pieces",
			shown: m6(t)
		},
		{
			label: "Diagnostics",
			shown: m6(n)
		}
	];
}
var b6 = {
	masked: {
		text: "masked",
		title: "Patient data is masked"
	},
	shown: {
		text: "unmasked",
		title: "Patient data is shown"
	}
}, x6 = (e) => p6(e, (e) => ({
	text: `${e} diagnostics`,
	title: "Diagnostics the engine reported"
}), (e) => ({
	text: "diagnostics unavailable",
	title: e
}));
function S6({ summary: e, diagnostics: t }, n, r) {
	return [
		{
			text: `${e.transactionSet} ${e.specVersion}`,
			title: "Transaction set and version"
		},
		{
			text: `${e.segments} segments`,
			title: "Segments in the file"
		},
		x6(t),
		b6[n],
		{
			text: c6(r),
			title: "The selected place in the file"
		}
	];
}
var C6 = () => new Event("oxedi-close-file", {
	bubbles: !0,
	composed: !0
}), w6 = (e) => h`<div class="read-failed" role="alert">
    <p class="note">${e}</p>
    <ox-button size="sm" @click=${(e) => e.target?.dispatchEvent(C6())}>Close the file</ox-button>
  </div>`, T6 = "loops", E6 = "text", eb = (e, t) => new CustomEvent("oxedi-show", {
	detail: {
		view: e,
		selection: t
	},
	bubbles: !0
}), tb = { kind: "none" }, nb = { kind: "none" }, rb = (e) => new CustomEvent("oxedi-shown-range", {
	detail: { range: e },
	bubbles: !0
}), ib = {
	generation: 0,
	ready: !1,
	shown: { kind: "none" },
	pages: /* @__PURE__ */ new Map()
}, ab = { kind: "absent" }, ob = (e, t) => e.pages.get(t) ?? ab, sb = (e) => Math.floor(e / 200), cb = (e) => ({
	cache: e,
	load: []
});
function lb(e) {
	if (!e.ready || e.shown.kind === "none") return cb(e);
	let { first: t, last: n } = e.shown, r = Array.from({ length: sb(n) - sb(t) + 1 }, (e, n) => sb(t) + n).filter((t) => !e.pages.has(t));
	if (r.length === 0) return cb(e);
	let i = new Map(e.pages);
	for (let e of r) i.set(e, { kind: "loading" });
	return {
		cache: {
			...e,
			pages: i
		},
		load: r.map((e) => ({
			page: e,
			range: {
				first: e * 200,
				limit: 200
			}
		}))
	};
}
function ub(e, t, n) {
	return !Number.isSafeInteger(t) || !Number.isSafeInteger(n) || t < 0 || n < t ? cb(e) : lb({
		...e,
		shown: {
			kind: "rows",
			first: t,
			last: n
		}
	});
}
function db(e, t, n, r) {
	return t !== e.generation || ob(e, n).kind !== "loading" ? cb(e) : cb({
		...e,
		pages: new Map(e.pages).set(n, r)
	});
}
function fb(e, t) {
	switch (t.kind) {
		case "range-shown": return ub(e, t.first, t.last);
		case "page-arrived": return db(e, t.generation, t.page, {
			kind: "loaded",
			rows: t.rows
		});
		case "page-failed": return db(e, t.generation, t.page, {
			kind: "failed",
			reason: t.reason
		});
		case "file-changed": return lb({
			...e,
			generation: e.generation + 1,
			ready: t.ready,
			pages: /* @__PURE__ */ new Map()
		});
	}
}
var pb = { kind: "pending" };
function mb(e, t) {
	let n = ob(e, sb(t));
	switch (n.kind) {
		case "absent":
		case "loading": return pb;
		case "failed": return {
			kind: "failed",
			reason: n.reason
		};
		case "loaded": {
			let e = n.rows[t - sb(t) * 200];
			return e === void 0 ? pb : {
				kind: "row",
				row: e
			};
		}
	}
}
// src/oxedi-viewer/segment-pages/page-cache-controller.ts
var hb = (e) => e instanceof Error ? e.message : String(e), gb = { kind: "none" }, _b = (e) => "repository" in e, vb = class {
	#e;
	#t = gb;
	#n = ib;
	constructor(e) {
		this.#e = e;
	}
	get cache() {
		return this.#n;
	}
	shown(e, t) {
		this.#r({
			kind: "range-shown",
			first: e,
			last: t
		});
	}
	fileChanged(e) {
		this.#t = e, this.#r({
			kind: "file-changed",
			ready: _b(e)
		});
	}
	#r(e) {
		let t = this.#n, { cache: n, load: r } = fb(t, e);
		this.#n = n, n.pages !== t.pages && this.#e.requestUpdate();
		let i = this.#t;
		if (_b(i)) for (let { page: e, range: t } of r) {
			let r = n.generation;
			i.repository.segments(t).then((t) => this.#r({
				kind: "page-arrived",
				generation: r,
				page: e,
				rows: t
			}), (t) => this.#r({
				kind: "page-failed",
				generation: r,
				page: e,
				reason: hb(t)
			}));
		}
	}
}, yb = [
	"neutral",
	"ok",
	"info",
	"warn",
	"error",
	"adjusted"
], bb = a(":host{--ox-tone-fg:var(--ox-neutral);--ox-tone-bg:var(--ox-neutral-bg);--ox-tone-edge:var(--ox-line-strong)}:host([tone=ok]){--ox-tone-fg:var(--ox-ok);--ox-tone-bg:var(--ox-ok-bg);--ox-tone-edge:var(--ox-ok)}:host([tone=info]){--ox-tone-fg:var(--ox-info);--ox-tone-bg:var(--ox-info-bg);--ox-tone-edge:var(--ox-info)}:host([tone=warn]){--ox-tone-fg:var(--ox-warn);--ox-tone-bg:var(--ox-warn-bg);--ox-tone-edge:var(--ox-warn)}:host([tone=error]){--ox-tone-fg:var(--ox-error);--ox-tone-bg:var(--ox-error-bg);--ox-tone-edge:var(--ox-error)}:host([tone=adjusted]){--ox-tone-fg:var(--ox-adjusted);--ox-tone-bg:var(--ox-adjusted-bg);--ox-tone-edge:var(--ox-adjusted)}"), xb = class extends _ {
	static properties = { tone: { reflect: !0 } };
	static styles = [bb, a(":host{--ox-status-pill-fg:var(--ox-tone-fg);--ox-status-pill-bg:var(--ox-tone-bg);vertical-align:middle;max-width:100%;display:inline-block}:host([hidden]){display:none}[part=pill]{box-sizing:border-box;height:var(--ox-pill-h);padding:0 var(--ox-space-2);border-radius:var(--ox-radius-full);background:var(--ox-status-pill-bg);color:var(--ox-status-pill-fg);font-family:var(--ox-font-sans);font-size:var(--ox-text-pill);font-weight:var(--ox-weight-strong);line-height:var(--ox-pill-h);white-space:nowrap;text-overflow:ellipsis;display:block;overflow:hidden}@media (forced-colors:active){[part=pill]{outline-offset:-1px;outline:1px solid #0000}}")];
	empty = new St("<ox-status-pill> has no text: put the state in it, as <ox-status-pill tone=\"error\">Error</ox-status-pill>");
	constructor() {
		super(), this.tone = "neutral";
	}
	willUpdate() {
		this.tone = xt(this.tone, yb, "neutral");
	}
	updated() {
		this.empty.check((this.textContent ?? "").trim() === "");
	}
	render() {
		return h`<span part="pill"><slot @slotchange=${() => this.requestUpdate()}></slot></span>`;
	}
};
customElements.get("ox-status-pill") || customElements.define("ox-status-pill", xb);
// src/components/ox-alert/ox-alert.ts
var Sb = [
	"error",
	"warn",
	"neutral"
], Cb = ["card", "tinted"], wb = {
	error: {
		word: "Error",
		shape: rt`<path d="M5.3 1.3h5.4l4 4v5.4l-4 4H5.3l-4-4V5.3z" /><path d="M8 4.6v4.1M8 11v.3" />`
	},
	warn: {
		word: "Warning",
		shape: rt`<path d="M8 1.8L15 14H1z" /><path d="M8 6v3.6M8 11.6v.3" />`
	},
	neutral: {
		word: "Note",
		shape: rt`<circle cx="8" cy="8" r="6.5" /><path d="M8 8v.3" />`
	}
}, Tb = class extends _ {
	static properties = {
		tone: { reflect: !0 },
		variant: { reflect: !0 }
	};
	static styles = [
		bb,
		Ct,
		a(":host{--ox-alert-severity:var(--ox-tone-fg);--ox-alert-bg:var(--ox-surface-1);--ox-alert-edge:var(--ox-line);display:block}:host([hidden]){display:none}:host([variant=tinted]){--ox-alert-bg:color-mix(in srgb, var(--ox-tone-bg) 55%, var(--ox-surface-1));--ox-alert-edge:color-mix(in srgb, var(--ox-tone-fg) 35%, var(--ox-line))}[part=alert]{grid-template-columns:var(--ox-space-4) minmax(0, 1fr) auto;gap:var(--ox-space-1) var(--ox-space-3);box-sizing:border-box;padding:var(--ox-space-3) var(--ox-space-4);border:1px solid var(--ox-alert-edge);border-radius:var(--ox-radius-lg);background:var(--ox-alert-bg);color:var(--ox-text);font-family:var(--ox-font-sans);font-size:var(--ox-text-md);overflow-wrap:anywhere;align-items:start;line-height:1.45;display:grid;position:relative}[part=alert]:before{content:\"\";border-radius:var(--ox-radius-lg) 0 0 var(--ox-radius-lg);background:var(--ox-alert-severity);width:3px;position:absolute;inset:-1px auto -1px -1px}[part=mark]{width:var(--ox-space-4);height:var(--ox-space-4);padding-top:var(--ox-space-1);fill:none;stroke:var(--ox-alert-severity);stroke-width:1.5px;stroke-linecap:round;stroke-linejoin:round}[part=heading]{align-items:center;gap:var(--ox-space-2);min-height:var(--ox-control-h-sm);min-width:0;font-size:var(--ox-text-lg);font-weight:var(--ox-weight-strong);flex-wrap:wrap;display:flex}[part=severity]{--ox-status-pill-fg:var(--ox-alert-severity)}::slotted([slot=action]){grid-area:1/3}[part=message],::slotted([slot=where]),::slotted([slot=raw]){grid-column:2/-1;min-width:0}::slotted([slot=where]){color:var(--ox-text-muted);font-size:var(--ox-text-sm)}::slotted([slot=raw]){margin-top:var(--ox-space-1);padding:var(--ox-space-1-5) var(--ox-space-2) var(--ox-space-2);border:1px solid var(--ox-line);border-radius:var(--ox-radius-md);background:var(--ox-surface);font-family:var(--ox-font-mono);font-size:var(--ox-text-sm);white-space:nowrap;text-overflow:ellipsis;overflow:hidden}@media (forced-colors:active){[part=alert]:before{background:canvastext}}")
	];
	untitled = new St("<ox-alert> has no title: add one line naming the problem, as <span slot=\"title\">Unreadable file</span>");
	constructor() {
		super(), this.tone = "error", this.variant = "card";
	}
	connectedCallback() {
		super.connectedCallback(), this.hasAttribute("role") || this.setAttribute("role", "alert");
	}
	willUpdate() {
		this.tone = xt(this.tone, Sb, "error"), this.variant = xt(this.variant, Cb, "card");
	}
	updated() {
		this.untitled.check(this.querySelector(":scope > [slot=\"title\"]") === null);
	}
	render() {
		let { word: e, shape: t } = wb[this.tone];
		return h`<div part="alert">
      <svg part="mark" viewBox="0 0 16 16" aria-hidden="true">${t}</svg>
      <div part="heading">
        <ox-status-pill part="severity" tone=${this.tone}><slot name="word">${e}</slot><span class="visually-hidden">: </span></ox-status-pill
        ><slot name="title" @slotchange=${() => this.requestUpdate()}></slot>
      </div>
      <slot name="action"></slot>
      <div part="message"><slot></slot></div>
      <slot name="where"></slot>
      <slot name="raw"></slot>
    </div>`;
	}
};
customElements.get("ox-alert") || customElements.define("ox-alert", Tb);
// src/components/ox-level-mark/ox-level-mark.ts
var Eb = [
	"interchange",
	"group",
	"transaction",
	"loop-1",
	"loop-2",
	"loop-3",
	"deeper"
], e8 = (e) => Eb[Math.min(Math.max(Math.trunc(e), 0), Eb.length - 1)] ?? "deeper", t8 = {
	interchange: "Interchange",
	group: "Functional group",
	transaction: "Transaction",
	"loop-1": "Loop, depth 1",
	"loop-2": "Loop, depth 2",
	"loop-3": "Loop, depth 3",
	deeper: "Loop, depth 4 or deeper"
}, n8 = {
	interchange: rt`<path d="M2 2h12v12H2z" />`,
	group: rt`<path d="M8 .8 15.2 8 8 15.2 .8 8z" />`,
	transaction: rt`<circle cx="8" cy="8" r="6.5" />`,
	"loop-1": rt`<path d="M8 1.5 15 14.5H1z" />`,
	"loop-2": rt`<path d="M5.5 3h5a5 5 0 0 1 0 10h-5a5 5 0 0 1 0-10z" />`,
	"loop-3": rt`<circle class="hollow" cx="8" cy="8" r="5.4" />`,
	deeper: rt`<path d="M4.2 1.5h7.6L15.5 8l-3.7 6.5H4.2L.5 8z" />`
}, r8 = (e) => t8[e], i8 = class extends _ {
	static properties = { level: { reflect: !0 } };
	static styles = a(":host{width:11px;height:11px;color:var(--ox-lv-interchange);vertical-align:middle;flex:none;display:inline-block}:host([level=group]){color:var(--ox-lv-group)}:host([level=transaction]){color:var(--ox-lv-transaction)}:host([level=loop-1]){color:var(--ox-lv-1)}:host([level=loop-2]){color:var(--ox-lv-2)}:host([level=loop-3]){color:var(--ox-lv-3)}:host([level=deeper]){color:var(--ox-lv-deep)}[part=mark]{fill:currentColor;width:100%;height:100%;display:block}.hollow{fill:none;stroke:currentColor;stroke-width:2.4px}");
	constructor() {
		super(), this.level = "interchange";
	}
	willUpdate() {
		this.level = xt(this.level, Eb, "deeper");
	}
	render() {
		return h`<svg part="mark" viewBox="0 0 16 16" role="img" aria-label=${t8[this.level]}>${n8[this.level]}</svg>`;
	}
};
customElements.get("ox-level-mark") || customElements.define("ox-level-mark", i8);
// src/components/ox-path-bar/ox-path-bar.ts
var a8 = ["navigate", "static"], o8 = (e) => e instanceof Error ? e.message : String(e), s8 = class extends _ {
	static properties = {
		steps: { attribute: !1 },
		label: {},
		mode: { reflect: !0 },
		copied: { state: !0 }
	};
	static styles = a(":host{font-family:var(--ox-font-mono);font-size:var(--ox-text-sm);color:var(--ox-text-muted);display:block}.bar{align-items:center;gap:var(--ox-space-1) var(--ox-space-2);flex-wrap:wrap;display:flex}[part=path]{flex-wrap:wrap;align-items:center;margin:0;padding:0;list-style:none;display:flex}li{align-items:center;display:inline-flex}[part=step],[part=here]{align-items:center;gap:var(--ox-space-1);padding:2px var(--ox-space-1);border-radius:var(--ox-radius-sm);display:inline-flex}button[part=step]{color:inherit;font:inherit;cursor:pointer;background:0 0;border:0}button[part=step]:hover{background:var(--ox-surface-2);color:var(--ox-text)}button[part=step]:focus-visible{outline:2px solid var(--ox-focus-ring);outline-offset:1px}[part=here]{color:var(--ox-syn-seg);font-weight:700}.sep{color:var(--ox-text-faint)}[part=status],.none{color:var(--ox-text-faint);font-family:var(--ox-font-sans)}");
	constructor() {
		super(), this.steps = [], this.label = "Path", this.mode = "navigate", this.copied = { kind: "idle" };
	}
	get text() {
		return this.steps.map((e) => e.label).join(" / ");
	}
	willUpdate(e) {
		this.mode = xt(this.mode, a8, "navigate"), e.has("steps") && (this.copied = { kind: "idle" });
	}
	render() {
		return this.steps.length === 0 ? h`<div class="bar" role="group" aria-label=${this.label}><span class="none">No place selected</span></div>` : h`<div class="bar" role="group" aria-label=${this.label}>
      <ol part="path">${this.steps.map((e, t) => this.step(e, t))}</ol>
      ${this.mode === "static" ? g : h`<ox-button variant="quiet" size="xs" @click=${this.copy}>Copy path</ox-button><span part="status" role="status">${this.said()}</span>`}
    </div>`;
	}
	step({ level: e, label: t }, n) {
		let r = h`<ox-level-mark level=${e}></ox-level-mark>`, i = n === this.steps.length - 1 ? h`<span part="here" aria-current="location">${r}${t}</span>` : this.mode === "static" ? h`<span part="step">${r}${t}</span>` : h`<button part="step" @click=${() => this.choose(n)}>${r}${t}</button>`;
		return h`<li>${n > 0 ? h`<span class="sep" aria-hidden="true">/</span>` : g}${i}</li>`;
	}
	said() {
		switch (this.copied.kind) {
			case "idle": return "";
			case "copied": return "Path copied";
			case "failed": return `The path was not copied: ${this.copied.reason}`;
		}
	}
	choose(e) {
		this.dispatchEvent(new CustomEvent("oxedi-path-step", {
			detail: { index: e },
			bubbles: !0,
			composed: !0
		}));
	}
	copy = async () => {
		try {
			await navigator.clipboard.writeText(this.text), this.copied = { kind: "copied" };
		} catch (e) {
			this.copied = {
				kind: "failed",
				reason: o8(e)
			};
		}
	};
};
customElements.get("ox-path-bar") || customElements.define("ox-path-bar", s8);
// src/oxedi-viewer/views/diagnostics/diagnostic-card.ts
var c8 = a(".where{align-items:center;gap:2px var(--ox-space-3);flex-wrap:wrap;display:flex}.fault{color:inherit;-webkit-text-decoration:underline wavy var(--ox-alert-severity);text-decoration:underline wavy var(--ox-alert-severity);text-underline-offset:4px;background:0 0;text-decoration-thickness:1.5px}.fault:empty{vertical-align:text-bottom;border-bottom:2px solid var(--ox-alert-severity);width:.6ch;height:1em;display:inline-block}ox-alert[aria-current=true]::part(alert){outline:2px solid var(--ox-accent);outline-offset:-1px}");
function l8(e) {
	switch (e.kind) {
		case "file": return "no segment";
		case "segment": return `segment ${e.segment}`;
		case "element": return `element ${e.element}, segment ${e.segment}`;
		case "component": return `element ${e.element}, component ${e.component}, segment ${e.segment}`;
	}
}
var u8 = { kind: "none" }, d8 = (e) => e === void 0 ? u8 : {
	kind: "span",
	start: e.start,
	end: e.end
};
function f8(e, t) {
	if (t.kind !== "element" && t.kind !== "component") return u8;
	let n = e.elements.filter((e) => e.position === t.element);
	return t.kind === "element" || n.length > 1 ? function(e) {
		let [t, n] = [e[0], e.at(-1)];
		return t === void 0 || n === void 0 ? u8 : {
			kind: "span",
			start: t.start,
			end: n.end
		};
	}(n) : d8(n[0]?.components.find((e) => e.position === t.component));
}
function p8(e, t) {
	let n = f8(e, t);
	if (n.kind === "none") return h`<div slot="raw">${e.line}</div>`;
	let { line: r } = e;
	return h`<div slot="raw">${r.slice(0, n.start)}<mark class="fault">${r.slice(n.start, n.end)}</mark>${r.slice(n.end)}</div>`;
}
function m8(e, t) {
	if (e.kind === "none") return g;
	if (e.kind === "decoded") return p8(e.detail, t);
	let { cached: n } = e;
	return h`<div slot="raw">${n.kind === "row" ? n.row.text.kind === "shown" ? n.row.text.text : "text hidden while masked" : n.kind === "failed" ? `not read: ${n.reason}` : "Reading…"}</div>`;
}
var h8 = (e) => e.path.map(({ name: e, ordinal: t }, n) => ({
	level: e8(n),
	label: `${e}#${t}`
}));
function g8({ row: e, line: t, selected: n, onShow: r }) {
	let { place: i } = e;
	return h`<ox-alert role="article" tone="neutral" aria-current=${n ? "true" : g}>
    <span slot="word">SNIP ${e.level}</span>
    <span slot="title">${e.kind}</span>
    ${i.kind === "file" ? g : h`<ox-button slot="action" size="sm" label="Show in Loops, segment ${i.segment}" @click=${() => r(i)}>Show in Loops</ox-button>`}
    ${e.rule}
    <div slot="where" class="where">
      <span>${l8(i)}</span>
      ${e.path.length === 0 ? g : h`<ox-path-bar mode="static" label="Loops open there" .steps=${h8(e)}></ox-path-bar>`}
    </div>
    ${m8(t, i)}
  </ox-alert>`;
}
// src/oxedi-viewer/views/diagnostics/filter.ts
var _8 = { kind: "all" }, v8 = [
	{
		level: 1,
		label: "Level 1 integrity"
	},
	{
		level: 2,
		label: "Level 2 requirements"
	},
	{
		level: 3,
		label: "Level 3 balancing"
	}
];
function y8(e) {
	let t = {
		1: 0,
		2: 0,
		3: 0
	};
	for (let n of e) t[n.level] += 1;
	return {
		all: e.length,
		levels: t
	};
}
var b8 = (e) => e.kind === "all" ? "all" : String(e.level), x8 = (e) => {
	let t = v8.find((t) => String(t.level) === e)?.level;
	return t === void 0 ? _8 : {
		kind: "level",
		level: t
	};
}, S8 = ({ all: e, levels: t }) => [{
	value: "all",
	label: `All ${e}`
}, ...v8.map(({ level: e, label: n }) => ({
	value: String(e),
	label: `${n} ${t[e]}`
}))], C8 = (e, t) => e.kind === "all" || t.level === e.level, w8 = [
	"wheel",
	"keydown",
	"pointerdown",
	"touchstart"
], T8 = (e) => e instanceof Error ? e.message : String(e);
function E8(e, { place: t }) {
	return e.kind === "none" || t.kind === "file" || t.segment !== e.segment ? !1 : e.kind === "segment" || t.kind !== "segment" && t.element === e.element;
}
var ex = class extends _ {
	static properties = {
		file: { attribute: !1 },
		selection: { attribute: !1 },
		diagnostics: { state: !0 },
		decoded: { state: !0 }
	};
	static styles = [c8, a(":host{box-sizing:border-box;height:100%;min-height:0;padding:var(--ox-space-4) var(--ox-space-6) var(--ox-space-6);background:var(--ox-surface);display:block;overflow:auto}.head{align-items:baseline;gap:var(--ox-space-2) var(--ox-space-3);margin-bottom:var(--ox-space-4);flex-wrap:wrap;display:flex}h2{font-size:var(--ox-text-lg);font-weight:var(--ox-weight-strong);margin:0}.head p{color:var(--ox-text-muted);margin:0}.head ox-choice-group{margin-left:auto}.cards{gap:var(--ox-space-3);max-width:1040px;margin:0;padding:0;list-style:none;display:grid}.note{margin:var(--ox-space-3) 0 0;color:var(--ox-text-muted)}")];
	#e = new vb(this);
	#t = !1;
	#n = new ResizeObserver(() => this.#i());
	#r = () => {
		this.#t = !1;
	};
	constructor() {
		super(), this.file = u6, this.selection = i6, this.diagnostics = { kind: "loading" }, this.decoded = /* @__PURE__ */ new Map();
	}
	connectedCallback() {
		super.connectedCallback();
		for (let e of w8) this.addEventListener(e, this.#r, { passive: !0 });
	}
	disconnectedCallback() {
		super.disconnectedCallback(), this.#n.disconnect();
		for (let e of w8) this.removeEventListener(e, this.#r);
	}
	updated(e) {
		let t = this.shadowRoot?.querySelector(".cards");
		t instanceof Element && this.#n.observe(t), e.has("selection") && (this.#t = this.selection.kind !== "none"), (e.has("selection") || e.has("diagnostics")) && this.#i();
	}
	#i() {
		this.#t && this.checkVisibility() && this.shadowRoot?.querySelector("ox-alert[aria-current=\"true\"]")?.scrollIntoView({ block: "nearest" });
	}
	willUpdate(e) {
		e.has("file") && this.#a(this.file), e.has("diagnostics") && this.#s();
	}
	render() {
		let { diagnostics: e } = this;
		switch (e.kind) {
			case "loading": return h`<p class="note" role="status">Reading the diagnostics of the file…</p>`;
			case "unavailable": return h`<p class="note">The engine does not give the diagnostics of this file: ${e.reason}</p>`;
			case "failed": return w6(`The diagnostics of the file were not read: ${e.reason}`);
			case "loaded": return this.#c(e.rows, e.counts, e.filter);
		}
	}
	#a(e) {
		if (this.diagnostics = { kind: "loading" }, this.#e.fileChanged(e), !d6(e)) return;
		let t = (t) => {
			this.file === e && (this.diagnostics = t);
		};
		e.repository.diagnostics().then((e) => t(e.kind === "read" ? {
			kind: "loaded",
			rows: e.value,
			counts: y8(e.value),
			filter: _8
		} : e), (e) => t({
			kind: "failed",
			reason: T8(e)
		}));
	}
	#o() {
		let { diagnostics: e } = this;
		return e.kind === "loaded" ? e.rows.filter((t) => C8(e.filter, t)) : [];
	}
	#s() {
		this.decoded = /* @__PURE__ */ new Map();
		let e = [...new Set(this.#o().slice(0, 200).flatMap(({ place: e }) => e.kind === "file" ? [] : [e.segment]))];
		for (let t of e) this.#e.shown(t, t);
		let { file: t, diagnostics: n } = this;
		d6(t) && t.mask !== "masked" && e.length !== 0 && t.repository.segmentDetails(e).then((e) => {
			this.file === t && this.diagnostics === n && (this.decoded = new Map(e.flatMap((e) => e.kind === "shown" ? [[e.segment, e]] : [])));
		}, () => void 0);
	}
	#c(e, t, n) {
		let r = this.#o(), i = r.length - 200, a = ({ place: e }) => {
			if (e.kind === "file") return { kind: "none" };
			let t = this.decoded.get(e.segment);
			return t === void 0 ? {
				kind: "segment",
				cached: mb(this.#e.cache, e.segment)
			} : {
				kind: "decoded",
				detail: t
			};
		};
		return h`<div class="head">
        <h2>Diagnostics</h2>
        <p>${e.length === 0 ? "The engine reported no diagnostic for this file." : `${e.length} diagnostics, by the SNIP level of their rule.`}</p>
        ${e.length === 0 ? g : h`<ox-choice-group label="Show" value=${b8(n)} .choices=${S8(t)} @oxedi-choice=${this.#l}></ox-choice-group>`}
      </div>
      <ul class="cards">
        ${r.slice(0, 200).map((e) => h`<li>${g8({
			row: e,
			line: a(e),
			selected: E8(this.selection, e),
			onShow: (e) => this.dispatchEvent(eb(T6, e))
		})}</li>`)}
      </ul>
      ${i > 0 ? h`<p class="note">${i} more diagnostics are not drawn: the view draws the first ${200}.</p>` : g}`;
	}
	#l = (e) => {
		this.diagnostics.kind === "loaded" && (this.diagnostics = {
			...this.diagnostics,
			filter: x8(e.detail.value)
		});
	};
};
customElements.get("oxedi-diagnostics-view") || customElements.define("oxedi-diagnostics-view", ex);
var tx = {
	id: "diagnostics",
	label: "Diagnostics",
	count: (e) => g6(e.diagnostics, "diagnostics"),
	render: ({ file: e, selection: t }) => h`<oxedi-diagnostics-view .file=${e} .selection=${t}></oxedi-diagnostics-view>`
}, nx = {
	ATTRIBUTE: 1,
	CHILD: 2,
	PROPERTY: 3,
	BOOLEAN_ATTRIBUTE: 4,
	EVENT: 5,
	ELEMENT: 6
}, rx = (e) => (...t) => ({
	_$litDirective$: e,
	values: t
}), ix = class {
	constructor(e) {}
	get _$AU() {
		return this._$AM._$AU;
	}
	_$AT(e, t, n) {
		this._$Ct = e, this._$AM = t, this._$Ci = n;
	}
	_$AS(e, t) {
		return this.update(e, t);
	}
	update(e, t) {
		return this.render(...t);
	}
}, { I: ax } = vt, ox = (e) => e, sx = () => document.createComment(""), cx = (e, t, n) => {
	let r = e._$AA.parentNode, i = t === void 0 ? e._$AB : t._$AA;
	if (n === void 0) n = new ax(r.insertBefore(sx(), i), r.insertBefore(sx(), i), e, e.options);
	else {
		let t = n._$AB.nextSibling, a = n._$AM, o = a !== e;
		if (o) {
			let t;
			n._$AQ?.(e), n._$AM = e, n._$AP !== void 0 && (t = e._$AU) !== a._$AU && n._$AP(t);
		}
		if (t !== i || o) {
			let e = n._$AA;
			for (; e !== t;) {
				let t = ox(e).nextSibling;
				ox(r).insertBefore(e, i), e = t;
			}
		}
	}
	return n;
}, lx = (e, t, n = e) => (e._$AI(t, n), e), ux = {}, dx = (e, t = ux) => e._$AH = t, fx = (e) => e._$AH, px = (e) => {
	e._$AR(), e._$AA.remove();
}, mx = (e, t, n) => {
	let r = /* @__PURE__ */ new Map();
	for (let i = t; i <= n; i++) r.set(e[i], i);
	return r;
}, hx = rx(class extends ix {
	constructor(e) {
		if (super(e), e.type !== nx.CHILD) throw Error("repeat() can only be used in text expressions");
	}
	dt(e, t, n) {
		let r;
		n === void 0 ? n = t : t !== void 0 && (r = t);
		let i = [], a = [], o = 0;
		for (let t of e) i[o] = r ? r(t, o) : o, a[o] = n(t, o), o++;
		return {
			values: a,
			keys: i
		};
	}
	render(e, t, n) {
		return this.dt(e, t, n).values;
	}
	update(e, [t, n, r]) {
		let i = fx(e), { values: a, keys: o } = this.dt(t, n, r);
		if (!Array.isArray(i)) return this.ut = o, a;
		let s = this.ut ??= [], c = [], l, u, d = 0, f = i.length - 1, p = 0, m = a.length - 1;
		for (; d <= f && p <= m;) if (i[d] === null) d++;
		else if (i[f] === null) f--;
		else if (s[d] === o[p]) c[p] = lx(i[d], a[p]), d++, p++;
		else if (s[f] === o[m]) c[m] = lx(i[f], a[m]), f--, m--;
		else if (s[d] === o[m]) c[m] = lx(i[d], a[m]), cx(e, c[m + 1], i[d]), d++, m--;
		else if (s[f] === o[p]) c[p] = lx(i[f], a[p]), cx(e, i[d], i[f]), f--, p++;
		else if (l === void 0 && (l = mx(o, p, m), u = mx(s, d, f)), l.has(s[d])) {
			if (l.has(s[f])) {
				let t = u.get(o[p]), n = t === void 0 ? null : i[t];
				if (n === null) {
					let t = cx(e, i[d]);
					lx(t, a[p]), c[p] = t;
				} else c[p] = lx(n, a[p]), cx(e, i[d], n), i[t] = null;
				p++;
			} else px(i[f]), f--;
		} else px(i[d]), d++;
		for (; p <= m;) {
			let t = cx(e, c[m + 1]);
			lx(t, a[p]), c[p++] = t;
		}
		for (; d <= f;) {
			let e = i[d++];
			e !== null && px(e);
		}
		return this.ut = o, dx(e, c), it;
	}
}), gx = "important", _x = " !" + gx, vx = rx(class extends ix {
	constructor(e) {
		if (super(e), e.type !== nx.ATTRIBUTE || e.name !== "style" || e.strings?.length > 2) throw Error("The `styleMap` directive must be used in the `style` attribute and must be the only part in the attribute.");
	}
	render(e) {
		return Object.keys(e).reduce((t, n) => {
			let r = e[n];
			return r == null ? t : t + `${n = n.includes("-") ? n : n.replace(/(?:^(webkit|moz|ms|o)|)(?=[A-Z])/g, "-$&").toLowerCase()}:${r};`;
		}, "");
	}
	update(e, [t]) {
		let { style: n } = e.element;
		if (this.ft === void 0) return this.ft = new Set(Object.keys(t)), this.render(t);
		for (let e of this.ft) t[e] ?? (this.ft.delete(e), e.includes("-") ? n.removeProperty(e) : n[e] = null);
		for (let e in t) {
			let r = t[e];
			if (r != null) {
				this.ft.add(e);
				let t = typeof r == "string" && r.endsWith(_x);
				e.includes("-") || t ? n.setProperty(e, t ? r.slice(0, -11) : r, t ? gx : "") : n[e] = r;
			}
		}
		return it;
	}
}), yx = (e, t, n) => Math.min(Math.max(e, t), n);
function bx({ count: e, rowHeight: t, offset: n, viewport: r, overscan: i }) {
	if (e <= 0 || t <= 0 || r <= 0) return { kind: "empty" };
	let a = Math.floor(Math.max(n, 0) / t), o = Math.ceil((Math.max(n, 0) + r) / t) - 1, s = yx(a - i, 0, e - 1);
	return {
		kind: "rows",
		first: s,
		last: yx(o + i, s, e - 1)
	};
}
function xx(e, t, n) {
	if (e.kind === "empty") return t >= 0 && t < n ? [t] : [];
	let r = Array.from({ length: e.last - e.first + 1 }, (t, n) => e.first + n);
	return t < 0 || t >= n || t >= e.first && t <= e.last ? r : t < e.first ? [t, ...r] : [...r, t];
}
function Sx(e, t, n, r) {
	let i = e * t;
	return i < n ? i : i + t > n + r ? i + t - r : n;
}
// src/components/ox-virtual-list/ox-virtual-list.ts
var Cx = ["listbox", "tree"], wx = {
	level: 1,
	position: 1,
	siblings: 1,
	expanded: "leaf"
}, Tx = 6, Ex = class extends _ {
	static properties = {
		count: { type: Number },
		rowHeight: {
			type: Number,
			attribute: "row-height"
		},
		label: {},
		selected: { attribute: !1 },
		renderRow: { attribute: !1 },
		semantics: { reflect: !0 },
		treeItem: { attribute: !1 },
		offset: { state: !0 },
		viewport: { state: !0 },
		focused: { state: !0 }
	};
	static styles = a(":host{min-height:0;display:block}:host([hidden]){display:none}[part=viewport]{box-sizing:border-box;overscroll-behavior:contain;height:100%;overflow:auto}.rows{min-width:100%;position:relative}::slotted([data-index]){box-sizing:border-box;cursor:default;align-items:center;display:flex;position:absolute;left:0;right:0;overflow:hidden}::slotted([data-index]:hover){background:var(--ox-surface)}::slotted([data-index][aria-selected=true]){background:var(--ox-adjusted-bg);box-shadow:inset 2px 0 var(--ox-accent)}::slotted([data-index]:focus-visible){outline:2px solid var(--ox-focus-ring);outline-offset:-2px}@media (forced-colors:active){::slotted([data-index][aria-selected=true]){color:highlighttext;forced-color-adjust:none;background:highlight}}");
	shown = { kind: "empty" };
	visible = { kind: "empty" };
	waiting = {
		reveal: "none",
		focus: !1
	};
	resizes = new ResizeObserver(([e]) => {
		this.viewport = e?.contentRect.height ?? 0;
	});
	unnamed = new St("<ox-virtual-list> has no label: name the list, as label=\"Segments\"");
	constructor() {
		super(), this.count = 0, this.rowHeight = 24, this.label = "", this.selected = { kind: "none" }, this.renderRow = () => h``, this.semantics = "listbox", this.treeItem = () => wx, this.offset = 0, this.viewport = 0, this.focused = 0;
	}
	disconnectedCallback() {
		super.disconnectedCallback(), this.resizes.disconnect();
	}
	firstUpdated() {
		let e = this.box();
		e !== void 0 && this.resizes.observe(e), this.selected.kind === "row" && this.reveal(this.selected.index, !1);
	}
	willUpdate(e) {
		Number.isSafeInteger(this.count) && this.count >= 0 || (this.count = 0), this.semantics = xt(this.semantics, Cx, "listbox"), this.focused = Math.min(this.focused, Math.max(this.count - 1, 0)), e.has("selected") && this.selected.kind === "row" && this.reveal(this.selected.index, !1), e.has("viewport") && this.viewport > 0 && this.resume();
	}
	resume() {
		let { reveal: e, focus: t } = this.waiting;
		this.waiting = {
			reveal: "none",
			focus: !1
		}, e !== "none" && this.reveal(e, !1), t && this.focusLater();
	}
	updated() {
		this.unnamed.check(this.label === "");
		let e = bx({
			count: this.count,
			rowHeight: this.rowHeight,
			offset: this.offset,
			viewport: this.viewport,
			overscan: Tx
		});
		yt(hx(xx(e, this.focused, this.count), (e) => e, (e) => this.row(e)), this);
		let t = bx({
			count: this.count,
			rowHeight: this.rowHeight,
			offset: this.offset,
			viewport: this.viewport,
			overscan: 0
		});
		e5(e, this.shown) && e5(t, this.visible) || (this.shown = e, this.visible = t, e.kind === "rows" && this.announce("oxedi-range-change", {
			first: e.first,
			last: e.last,
			shown: t
		}));
	}
	render() {
		return h`<div part="viewport" role=${this.semantics} aria-label=${this.label || g} @scroll=${this.scrolled} @keydown=${this.keyed} @click=${this.clicked}>
      <div class="rows" style=${vx({ height: `${this.count * this.rowHeight}px` })}><slot></slot></div>
    </div>`;
	}
	row(e) {
		let t = this.selected.kind === "row" && this.selected.index === e, n = vx({
			top: `${e * this.rowHeight}px`,
			height: `${this.rowHeight}px`
		}), r = this.semantics === "tree" ? this.treeItem(e) : {
			...wx,
			level: NaN,
			position: e + 1,
			siblings: this.count
		};
		return h`<div role=${this.semantics === "tree" ? "treeitem" : "option"} data-index=${e} style=${n}
      aria-level=${Number.isNaN(r.level) ? g : r.level} aria-setsize=${r.siblings} aria-posinset=${r.position}
      aria-expanded=${r.expanded === "leaf" ? g : String(r.expanded === "open")}
      aria-selected=${String(t)} tabindex=${e === this.focused ? 0 : -1}>${this.renderRow(e)}</div>`;
	}
	focusRow(e) {
		this.count !== 0 && (this.focused = Math.min(Math.max(Math.trunc(e), 0), this.count - 1), this.reveal(this.focused, !0), this.focusLater());
	}
	focusLater() {
		this.viewport === 0 ? this.waiting = {
			...this.waiting,
			focus: !0
		} : this.updateComplete.then(() => this.querySelector(`:scope > [data-index="${this.focused}"]`)?.focus());
	}
	box() {
		let e = this.shadowRoot?.querySelector("[part=\"viewport\"]");
		return e instanceof HTMLElement ? e : void 0;
	}
	scrolled = () => {
		this.offset = this.box()?.scrollTop ?? 0;
	};
	clicked = (e) => {
		let t = e.target instanceof Element ? e.target.closest("[data-index]") : null, n = Number(t?.getAttribute("data-index"));
		t !== null && Number.isSafeInteger(n) && this.choose(n);
	};
	keyed = (e) => {
		let t = Math.max(Math.floor(this.viewport / this.rowHeight) - 1, 1), n = t5.get(e.key);
		n !== void 0 && this.count !== 0 && (e.preventDefault(), this.choose(Math.min(Math.max(n(this.focused, t, this.count), 0), this.count - 1)), this.focusLater());
	};
	choose(e) {
		this.focused = e, this.reveal(e, !0), this.announce("oxedi-row-select", { index: e });
	}
	reveal(e, t) {
		let n = this.box();
		t || (this.focused = e), this.viewport === 0 && (this.waiting = {
			...this.waiting,
			reveal: e
		}), n !== void 0 && this.viewport !== 0 && (n.scrollTop = Sx(e, this.rowHeight, n.scrollTop, this.viewport), this.offset = n.scrollTop);
	}
	announce(e, t) {
		this.dispatchEvent(new CustomEvent(e, {
			detail: t,
			bubbles: !0,
			composed: !0
		}));
	}
}, e5 = (e, t) => e.kind === t.kind && (e.kind === "empty" || t.kind === "rows" && e.first === t.first && e.last === t.last), t5 = /* @__PURE__ */ new Map([
	["ArrowDown", (e) => e + 1],
	["ArrowUp", (e) => e - 1],
	["PageDown", (e, t) => e + t],
	["PageUp", (e, t) => e - t],
	["Home", () => 0],
	["End", (e, t, n) => n - 1]
]);
customElements.get("ox-virtual-list") || customElements.define("ox-virtual-list", Ex);
// src/oxedi-viewer/views/loops/tree.ts
var n5 = (e) => e.kind === "loop" ? 1 : e.last - e.first + 1;
function r5(e, t, n, r) {
	let i = [], a = n;
	for (let n of t) {
		let t = e[n];
		t !== void 0 && (t.first > a && i.push({
			kind: "segments",
			first: a,
			last: t.first - 1
		}), i.push({
			kind: "loop",
			loop: n
		}), a = t.last + 1);
	}
	return a <= r && i.push({
		kind: "segments",
		first: a,
		last: r
	}), i;
}
function i5(e, t) {
	let n = e.map(() => []), r = [];
	e.forEach((e, t) => (e.parent.kind === "root" ? r : n[e.parent.index] ?? []).push(t));
	let i = e.map((t, r) => r5(e, n[r] ?? [], t.first, t.last)), a = i.map((e) => e.reduce((e, t) => e + n5(t), 0));
	return {
		loops: e,
		roots: r5(e, r, 0, t - 1),
		children: i,
		counts: a
	};
}
var a5 = (e, t) => t.kind === "segment" ? t.segment : e.loops[t.loop]?.first ?? 0;
function o5(e, t, n, r) {
	let [i, a] = [t[n], t[r]];
	return {
		first: i === void 0 ? 0 : a5(e, i),
		last: a === void 0 ? 0 : s5(e, a)
	};
}
var s5 = (e, t) => t.kind === "loop" && !t.open ? e.loops[t.loop]?.last ?? 0 : a5(e, t);
function c5(e, t) {
	let n = [], r = (i, a, o) => {
		let s = i.reduce((e, t) => e + n5(t), 0), c = 0;
		for (let l of i) {
			if (l.kind === "segments") {
				for (let e = l.first; e <= l.last; e += 1) c += 1, n.push({
					kind: "segment",
					segment: e,
					place: {
						depth: a,
						position: c,
						siblings: s,
						parent: o
					}
				});
				continue;
			}
			c += 1;
			let i = !t.has(l.loop), u = n.length;
			n.push({
				kind: "loop",
				loop: l.loop,
				open: i,
				count: e.counts[l.loop] ?? 0,
				place: {
					depth: a,
					position: c,
					siblings: s,
					parent: o
				}
			}), i && r(e.children[l.loop] ?? [], a + 1, {
				kind: "row",
				index: u
			});
		}
	};
	return r(e.roots, 0, { kind: "root" }), n;
}
var l5 = (e) => new Set(e.loops.flatMap((t, n) => t.depth >= 3 && (e.counts[n] ?? 0) > 0 ? [n] : []));
function u5(e, t, n) {
	let r = new Set(t), i = e.roots;
	for (;;) {
		let t = d5(e, i, n);
		if (t === void 0) return r;
		r.delete(t), i = e.children[t] ?? [];
	}
}
function d5(e, t, n) {
	let [r, i] = [0, t.length];
	for (; r < i;) {
		let a = r + i >> 1, o = t[a];
		o !== void 0 && (o.kind === "loop" ? e.loops[o.loop]?.first ?? 0 : o.first) <= n ? r = a + 1 : i = a;
	}
	let a = t[r - 1];
	return a?.kind === "loop" && (e.loops[a.loop]?.last ?? -1) >= n ? a.loop : void 0;
}
function f5(e, t, n) {
	let [r, i] = [0, t.length];
	for (; r < i;) {
		let a = r + i >> 1, o = t[a];
		o !== void 0 && a5(e, o) <= n ? r = a + 1 : i = a;
	}
	return Math.max(r - 1, 0);
}
var p5 = { kind: "none" }, m5 = (e, t) => ({
	kind: "focus",
	index: Math.min(Math.max(t, 0), e.length - 1)
});
function h5(e, t, n) {
	let r = e[t];
	return r === void 0 ? p5 : n === "ArrowRight" ? r.kind !== "loop" || r.count === 0 ? p5 : r.open ? m5(e, t + 1) : {
		kind: "open",
		loop: r.loop
	} : r.kind === "loop" && r.open && r.count > 0 ? {
		kind: "close",
		loop: r.loop
	} : r.place.parent.kind === "row" ? m5(e, r.place.parent.index) : p5;
}
function g5(e, t, n, r) {
	switch (n) {
		case "ArrowDown": return m5(e, t + 1);
		case "ArrowUp": return m5(e, t - 1);
		case "PageDown": return m5(e, t + r);
		case "PageUp": return m5(e, t - r);
		case "Home": return m5(e, 0);
		case "End": return m5(e, e.length - 1);
		case "ArrowRight":
		case "ArrowLeft": return h5(e, t, n);
		default: return p5;
	}
}
function _5(e, t, n, r) {
	let i = r.toLowerCase();
	for (let r = 1; r <= t.length; r += 1) {
		let a = (n + r) % t.length, o = t[a];
		if (o?.kind === "loop" && (e.loops[o.loop]?.name.toLowerCase().startsWith(i) ?? !1)) return {
			kind: "focus",
			index: a
		};
	}
	return p5;
}
// src/oxedi-viewer/views/loops/rows.ts
var v5 = a("[role=treeitem]{gap:var(--ox-space-1);white-space:nowrap;overflow:hidden}.rail{opacity:.75;background:linear-gradient(currentColor,currentColor) 5.5px 0/2px 100% no-repeat;flex:none;align-self:stretch;width:13px}.twisty{width:14px;color:var(--ox-text-faint);text-align:center;flex:none}.loop{color:var(--ox-text);font-weight:var(--ox-weight-strong)}.count{padding-left:var(--ox-space-2);color:var(--ox-text-faint);font-size:var(--ox-text-xs);margin-left:auto}.stop{box-sizing:border-box;border:1.5px solid;border-radius:50%;flex:none;width:9px;height:9px;margin:0 3px}[aria-selected=true] .stop{background:currentColor}.num{color:var(--ox-text-faint);flex:none}.id{color:var(--ox-syn-seg);font-weight:var(--ox-weight-strong);flex:none}.preview{min-width:0;color:var(--ox-text-muted);text-overflow:ellipsis;overflow:hidden}.lv-interchange{color:var(--ox-lv-interchange)}.lv-group{color:var(--ox-lv-group)}.lv-transaction{color:var(--ox-lv-transaction)}.lv-loop-1{color:var(--ox-lv-1)}.lv-loop-2{color:var(--ox-lv-2)}.lv-loop-3{color:var(--ox-lv-3)}.lv-deeper{color:var(--ox-lv-deep)}"), y5 = 7, b5 = (e) => e === void 0 ? "" : `${e.name}#${e.ordinal}`;
function x5(e) {
	let t = e.kind === "loop" && e.count > 0 ? e.open ? "open" : "closed" : "leaf";
	return {
		level: e.place.depth + 1,
		position: e.place.position,
		siblings: e.place.siblings,
		expanded: t
	};
}
var S5 = (e) => h`${Array.from({ length: Math.min(e, y5) }, (e, t) => h`<span class="rail lv-${e8(t)}"></span>`)}`;
function C5(e) {
	switch (e.kind) {
		case "pending": return "…";
		case "failed": return `not read: ${e.reason}`;
		case "row": return e.row.text.kind === "shown" ? e.row.text.text : "text hidden while masked";
	}
}
function w5(e, t, n) {
	if (t.kind === "loop") {
		let n = e.loops[t.loop];
		return h`${S5(t.place.depth)}<span class="twisty" aria-hidden="true">${t.count > 0 ? t.open ? "▾" : "▸" : ""}</span>
      <ox-level-mark level=${e8(n?.depth ?? 0)}></ox-level-mark><span class="loop">${b5(n)}</span>
      ${t.open ? g : h`<span class="count">${t.count}</span>`}`;
	}
	let r = n(t.segment), i = r.kind === "row" && r.row.id.kind === "named" ? r.row.id.id : "";
	return h`${S5(t.place.depth)}<span class="stop lv-${e8(t.place.depth - 1)}"></span><span class="num">${t.segment}</span
    ><span class="id">${i}</span><span class="preview">${C5(r)}</span>`;
}
// src/components/ox-segment-ruler/ox-segment-ruler.ts
var T5 = { kind: "none" }, E5 = (e) => e.map((e) => e.text).join(""), e7 = class extends _ {
	static properties = {
		pieces: { attribute: !1 },
		marked: { attribute: !1 },
		label: {},
		gutter: {},
		focused: { state: !0 }
	};
	static styles = a(":host{padding:var(--ox-space-3) var(--ox-space-4) var(--ox-space-3) 0;border:1px solid var(--ox-line);border-radius:var(--ox-radius-lg);background:var(--ox-surface);font-family:var(--ox-font-mono);align-items:stretch;display:flex;overflow-x:auto}.gutter{min-width:54px;margin-right:var(--ox-space-3);padding:5px var(--ox-space-3) 0 var(--ox-space-2);border-right:1px solid var(--ox-line);color:var(--ox-text-faint);font-size:var(--ox-text-sm);text-align:right;flex:none}[part=line]{padding-left:var(--ox-space-3);align-items:flex-start;display:flex}.cell{border-radius:var(--ox-radius-md);flex-direction:column;align-items:center;padding:0 1px;display:flex}.cell:focus-visible{outline:2px solid var(--ox-focus-ring);outline-offset:1px}.v{border-radius:var(--ox-radius-md);color:var(--ox-syn-text);white-space:pre;padding:0 3px;font-size:19px;line-height:30px}.id .v{color:var(--ox-syn-seg);font-weight:var(--ox-weight-strong)}.p{color:var(--ox-text-faint);font-size:var(--ox-text-xs);margin-top:7px;padding:0 3px}.d,.sub{color:var(--ox-syn-delim);font-size:19px;line-height:30px}.empty .v{color:var(--ox-text-faint)}.cell.hl>.v,.value.hl{background:var(--ox-adjusted-bg)}.cell.hl>.p{color:var(--ox-accent)}");
	constructor() {
		super(), this.pieces = [], this.marked = T5, this.label = "Segment", this.gutter = "", this.focused = 0;
	}
	willUpdate(e) {
		e.has("pieces") && (this.focused = 0);
	}
	render() {
		let e = 0;
		return h`${this.gutter === "" ? g : h`<span class="gutter">${this.gutter}</span>`}
      <div part="line" role="list" aria-label=${this.label} @keydown=${this.keyed} @focusout=${this.left} @pointerleave=${this.left}>
        ${this.pieces.map((t) => this.piece(t, t.kind === "element" ? e++ : -1))}
      </div>`;
	}
	piece(e, t) {
		switch (e.kind) {
			case "id": return h`<span class="cell id" aria-hidden="true"><span class="v">${e.text}</span><span class="p">id</span></span>`;
			case "delimiter": return h`<span class="d" aria-hidden="true">${e.text}</span>`;
			case "element": return this.element(e, t);
		}
	}
	element(e, t) {
		let n = E5(e.parts), r = this.isMarked(e.key);
		return h`<span
      class="cell ${n === "" ? "empty" : ""} ${r ? "hl" : ""}"
      role="listitem"
      tabindex=${t === this.focused ? 0 : -1}
      data-index=${t}
      aria-label="${e.label}: ${n === "" ? "empty" : n}"
      @pointerenter=${() => this.point(e.key)}
      @focus=${() => this.point(e.key)}
      ><span class="v">${e.parts.map((e) => this.partOf(e))}</span><span class="p">${e.label}</span></span
    >`;
	}
	partOf(e) {
		return e.kind === "delimiter" ? h`<span class="sub">${e.text}</span>` : h`<span class="value ${this.isMarked(e.key) ? "hl" : ""}" @pointerenter=${(t) => (t.stopPropagation(), this.point(e.key))}
      >${e.text === "" ? " " : e.text}</span
    >`;
	}
	isMarked(e) {
		return this.marked.kind === "piece" && this.marked.key === e;
	}
	point(e) {
		this.announce({
			kind: "piece",
			key: e
		});
	}
	left = (e) => {
		let t = e instanceof FocusEvent ? e.relatedTarget : null;
		t instanceof Node && this.shadowRoot?.contains(t) || this.announce(T5);
	};
	keyed = (e) => {
		let t = this.pieces.filter((e) => e.kind === "element").length, n = (/* @__PURE__ */ new Map([
			["ArrowRight", this.focused + 1],
			["ArrowLeft", this.focused - 1],
			["Home", 0],
			["End", t - 1]
		])).get(e.key);
		n !== void 0 && t !== 0 && (e.preventDefault(), this.focused = Math.min(Math.max(n, 0), t - 1), this.updateComplete.then(() => this.shadowRoot?.querySelector(`[data-index="${this.focused}"]`)?.focus()));
	};
	announce(e) {
		this.dispatchEvent(new CustomEvent("oxedi-piece-point", {
			detail: { mark: e },
			bubbles: !0,
			composed: !0
		}));
	}
};
customElements.get("ox-segment-ruler") || customElements.define("ox-segment-ruler", e7);
// src/oxedi-viewer/views/loops/detail-data.ts
var t7 = { kind: "none" }, n7 = (e) => String(e).padStart(2, "0"), r7 = (e) => String(e), i7 = (e, t) => `${e}.${t}`, a7 = (e, t) => e.kind === "piece" && (e.key === t || e.key.startsWith(`${t}.`));
function o7({ position: e, components: t }, n) {
	let r = t.length === 1, i = [{
		kind: "delimiter",
		text: n
	}];
	return t.flatMap((t, n) => [...n > 0 ? i : [], {
		kind: "value",
		key: i7(e, t.position),
		text: t.value,
		label: r ? n7(e) : `${n7(e)}-${t.position}`
	}]);
}
function s7({ id: e, line: t, delimiters: n, elements: r }) {
	let i = e.kind === "named" ? e.id : "";
	return [
		{
			kind: "id",
			text: i
		},
		...r.flatMap((e, a) => [{
			kind: "delimiter",
			text: t.slice(r[a - 1]?.end ?? i.length, e.start)
		}, {
			kind: "element",
			key: r7(e.position),
			label: n7(e.position),
			parts: o7(e, n.component)
		}]),
		{
			kind: "delimiter",
			text: n.terminator
		}
	];
}
function c7(e) {
	let { segment: t } = e, n = (t) => e.kind === "shown" ? {
		kind: "shown",
		text: t
	} : { kind: "hidden" }, r = (e) => e.map((e) => "value" in e ? e.value : ""), i = e.kind === "shown" ? e.delimiters.component : "";
	return e.elements.flatMap(({ position: e, name: a, components: o }) => {
		let s = {
			key: r7(e),
			label: n7(e),
			name: a,
			value: n(r(o).join(i)),
			level: "element",
			choice: {
				kind: "element",
				segment: t,
				element: e
			}
		};
		return o.length === 1 ? [s] : [s, ...o.map((r) => ({
			key: i7(e, r.position),
			label: `${n7(e)}-${r.position}`,
			name: r.name,
			value: n("value" in r ? r.value : ""),
			level: "component",
			choice: {
				kind: "component",
				segment: t,
				element: e,
				component: r.position
			}
		}))];
	});
}
// src/oxedi-viewer/views/loops/elements-table.ts
var l7 = a(".els{border-collapse:collapse;width:100%;font-size:var(--ox-text-control)}.els th{padding:0 var(--ox-space-2) var(--ox-space-1-5) 0;border-bottom:1px solid var(--ox-line);color:var(--ox-text-muted);font-size:var(--ox-text-sm);font-weight:var(--ox-weight-medium);text-align:left}.els td{padding:var(--ox-space-1-5) var(--ox-space-2) var(--ox-space-1-5) 0;border-bottom:1px solid var(--ox-line);vertical-align:top}.els .pos{padding:0 var(--ox-space-1);border-radius:var(--ox-radius-sm);color:var(--ox-text-muted);font:inherit;font-family:var(--ox-font-mono);cursor:pointer;background:0 0;border:0}.els .pos:focus-visible{outline:2px solid var(--ox-focus-ring);outline-offset:1px}.els .component .pos{margin-left:var(--ox-space-3)}.els .val{font-family:var(--ox-font-mono);white-space:pre}.els .na{color:var(--ox-text-faint)}.els tr.hl td{background:var(--ox-adjusted-bg)}.els tr.hl .pos{color:var(--ox-accent)}"), u7 = (e) => e.kind === "named" ? h`${e.name}` : h`<span class="na">not given</span>`;
function d7({ key: e, label: t, name: n, value: r, level: i, choice: a }, { pointed: o, onPoint: s, onChoose: c }) {
	let l = () => s({
		kind: "piece",
		key: e
	});
	return h`<tr class="${i} ${a7(o, e) ? "hl" : ""}" @pointerenter=${l}>
    <td><button class="pos" aria-label="Select ${i} ${t}" @focus=${l} @click=${() => c(a)}>${t}</button></td>
    <td>${u7(n)}</td>
    <td class="val">${r.kind === "hidden" ? h`<span class="na">hidden while masked</span>` : r.text === "" ? h`<span class="na">empty</span>` : h`${r.text}`}</td>
  </tr>`;
}
function f7(e) {
	let t = (t) => {
		let n = t instanceof FocusEvent ? t.relatedTarget : null;
		n instanceof Element && n.closest(".els") || e.onPoint({ kind: "none" });
	};
	return h`<table class="els" @pointerleave=${t} @focusout=${t}>
    <thead><tr><th scope="col">Pos</th><th scope="col">Element</th><th scope="col">Value</th></tr></thead>
    <tbody>${e.rows.map((t) => d7(t, e))}</tbody>
  </table>`;
}
// src/oxedi-viewer/views/loops/lines-around.ts
var p7 = a(".ctx{padding:var(--ox-space-1-5) 0;border:1px solid var(--ox-line);border-radius:var(--ox-radius-lg);background:var(--ox-surface);font-family:var(--ox-font-mono);font-size:var(--ox-text-sm);margin:0;list-style:none;overflow:hidden}.ctx li{min-width:0;padding:1px var(--ox-space-2) 1px 0;white-space:nowrap;display:flex}.ctx .num{min-width:56px;padding-right:var(--ox-space-3);color:var(--ox-text-faint);text-align:right;flex:none}.ctx .txt{text-overflow:ellipsis;min-width:0;overflow:hidden}.ctx .cur{background:var(--ox-adjusted-bg);box-shadow:inset 2px 0 var(--ox-accent)}.ctx .cur .num{color:var(--ox-accent)}.ctx .gap{height:9px;margin:0 var(--ox-space-3) 0 56px;border-top:1px dashed var(--ox-line);padding:0;transform:translateY(4px)}.ctx .note{color:var(--ox-text-muted);font-family:var(--ox-font-sans);font-style:italic}"), m7 = (e, t) => ({
	first: Math.max(e - 4, 0),
	last: Math.min(e + 4, t - 1)
});
function h7(e) {
	switch (e.kind) {
		case "pending": return h`<span class="note">Reading…</span>`;
		case "failed": return h`<span class="note">not read: ${e.reason}</span>`;
		case "row": return e.row.text.kind === "shown" ? h`${e.row.text.text}` : h`<span class="note">${e.row.id.kind === "named" ? e.row.id.id : ""} text hidden while masked</span>`;
	}
}
function g7(e, t, n) {
	let { first: r, last: i } = m7(t, n), a = Array.from({ length: i - r + 1 }, (e, t) => r + t);
	return h`<ol class="ctx" aria-label="Lines ${r} to ${i} of the file">
    ${r > 0 ? h`<li class="gap" aria-hidden="true"></li>` : g}
    ${a.map((n) => h`<li class=${n === t ? "cur" : ""} aria-current=${n === t ? "true" : g}>
        <span class="num">${n}</span><span class="txt">${h7(mb(e, n))}</span>
      </li>`)}
    ${i < n - 1 ? h`<li class="gap" aria-hidden="true"></li>` : g}
  </ol>`;
}
// src/oxedi-viewer/views/loops/segment-detail.css?inline
var _7 = ":host{flex-direction:column;min-height:0;display:flex}.pane{box-sizing:border-box;min-height:0;padding:var(--ox-space-4) var(--ox-space-6) var(--ox-space-6);flex:auto;overflow:auto}.pane:focus-visible{outline:2px solid var(--ox-focus-ring);outline-offset:-2px}h2{align-items:baseline;gap:var(--ox-space-3);margin:0 0 var(--ox-space-3);color:var(--ox-syn-seg);font-family:var(--ox-font-mono);font-size:var(--ox-text-lg);display:flex}.where{color:var(--ox-text-muted);font-size:var(--ox-text-sm);font-weight:var(--ox-weight-regular)}ox-segment-ruler{margin-bottom:var(--ox-space-4)}.split{gap:var(--ox-space-6);grid-template-columns:minmax(0,1.25fr) minmax(0,1fr);align-items:start;display:grid}h3{margin:0 0 var(--ox-space-2);font-size:var(--ox-text-control);font-weight:var(--ox-weight-strong)}.aside{margin-left:var(--ox-space-1-5);color:var(--ox-text-faint);font-weight:var(--ox-weight-regular)}.note{margin:0 0 var(--ox-space-3);color:var(--ox-text-muted)}", v7 = (e) => e instanceof Error ? e.message : String(e), y7 = (e) => e.kind === "named" ? e.id : "a piece without an identifier";
function b7(e) {
	switch (e.kind) {
		case "shown": return {
			kind: "loaded",
			detail: e
		};
		case "hidden": return {
			kind: "hidden",
			detail: e
		};
		case "unavailable": return {
			kind: "failed",
			segment: e.segment,
			reason: e.reason
		};
	}
}
var x7 = (e) => e.kind === "element" ? {
	kind: "piece",
	key: r7(e.element)
} : e.kind === "component" ? {
	kind: "piece",
	key: i7(e.element, e.component)
} : t7, S7 = class extends _ {
	static properties = {
		file: { attribute: !1 },
		selection: { attribute: !1 },
		detail: { state: !0 },
		pointed: { state: !0 }
	};
	static get styles() {
		return [
			l7,
			p7,
			a(_7)
		];
	}
	#e = new vb(this);
	constructor() {
		super(), this.file = u6, this.selection = i6, this.detail = { kind: "none" }, this.pointed = t7;
	}
	willUpdate(e) {
		e.has("file") && this.#e.fileChanged(this.file);
		let t = e.get("selection"), n = t === void 0 || t.kind === "none" || this.selection.kind === "none" || t.segment !== this.selection.segment;
		(e.has("file") || e.has("selection") && n) && this.#n();
	}
	render() {
		return h`<div class="pane" role="group" aria-label="Segment detail" tabindex="0">${this.#t()}</div>`;
	}
	#t() {
		let { detail: e } = this;
		switch (e.kind) {
			case "none": return h`<p class="note">Choose a segment in the tree to see its elements.</p>`;
			case "loading": return h`<p class="note" role="status">Reading segment ${e.segment}…</p>`;
			case "failed": return h`<p class="note">The elements of segment ${e.segment} are not shown: ${e.reason}</p>${this.#o(e.segment)}`;
			case "hidden": return h`<h2>${y7(e.detail.id)}<span class="where">segment ${e.detail.segment}</span></h2>
          <p class="note">Its text is hidden while masked: the elements show their names, not their values.</p>${this.#a(e.detail)}`;
			case "loaded": return this.#i(e.detail);
		}
	}
	#n() {
		let { file: e, selection: t } = this;
		if (this.pointed = t7, !d6(e) || t.kind === "none") {
			this.detail = { kind: "none" };
			return;
		}
		let n = t.segment;
		this.detail = {
			kind: "loading",
			segment: n
		};
		let r = m7(n, this.#r());
		this.#e.shown(r.first, r.last);
		let i = (t) => {
			this.file === e && this.selection.kind !== "none" && this.selection.segment === n && (this.detail = t);
		};
		e.repository.segmentDetail(n).then((e) => i(b7(e)), (e) => i({
			kind: "failed",
			segment: n,
			reason: v7(e)
		}));
	}
	#r() {
		let { file: e } = this;
		return d6(e) && e.facts.segments.kind === "read" ? e.facts.segments.value : 0;
	}
	#i(e) {
		let t = this.pointed.kind === "none" ? x7(this.selection) : this.pointed;
		return h`<h2>${y7(e.id)}<span class="where">segment ${e.segment} of ${this.#r()}</span></h2>
      <ox-segment-ruler
        label="Segment ${e.segment}, decoded"
        gutter=${String(e.segment)}
        .pieces=${s7(e)}
        .marked=${t}
        @oxedi-piece-point=${(e) => this.pointed = e.detail.mark}
      ></ox-segment-ruler>
      ${this.#a(e)}`;
	}
	#a(e) {
		return h`<div class="split">
      <div>
        <h3>Elements<span class="aside">${e.elements.length} positions</span></h3>
        ${f7({
			rows: c7(e),
			pointed: this.pointed.kind === "none" ? x7(this.selection) : this.pointed,
			onPoint: (e) => this.pointed = e,
			onChoose: (e) => this.dispatchEvent(l6(e))
		})}
      </div>
      <div>${this.#o(e.segment)}</div>
    </div>`;
	}
	#o(e) {
		return h`<h3>
        Around it in the file
        <ox-button variant="inline" label="Show in Text, segment ${e}" @click=${() => this.dispatchEvent(eb(E6, {
			kind: "segment",
			segment: e
		}))}>Show in Text</ox-button>
      </h3>
      ${g7(this.#e.cache, e, this.#r())}`;
	}
}, C7 = ":host{grid-template-columns:minmax(16rem,340px) minmax(0,1fr);height:100%;min-height:0;display:grid}.left{border-right:1px solid var(--ox-line);background:var(--ox-surface);flex-direction:column;min-height:0;display:flex;overflow:hidden}details{border-bottom:1px solid var(--ox-line);flex:none}summary{align-items:center;gap:var(--ox-space-2);padding:var(--ox-space-2) var(--ox-space-3);cursor:pointer;font-size:var(--ox-text-control);font-weight:var(--ox-weight-strong);display:flex}summary:focus-visible{outline:2px solid var(--ox-focus-ring);outline-offset:-2px}.version{color:var(--ox-text-muted);font-family:var(--ox-font-mono);font-size:var(--ox-text-sm);font-weight:var(--ox-weight-regular);margin-left:auto}h2{padding:var(--ox-space-2) var(--ox-space-3) var(--ox-space-1);font-size:var(--ox-text-control);font-weight:var(--ox-weight-strong);flex:none;margin:0}[part=tree]{min-height:0;font-family:var(--ox-font-mono);font-size:var(--ox-text-control);flex:auto}.right{background:var(--ox-surface-1);flex-direction:column;min-width:0;min-height:0;display:flex}ox-path-bar{padding:var(--ox-space-2) var(--ox-space-6);border-bottom:1px solid var(--ox-line);flex:none}[part=detail]{flex:auto;min-height:0}.note{padding:var(--ox-space-4);color:var(--ox-text-muted);margin:0}", w7 = 24, T7 = 600, E7 = (e) => e instanceof Error ? e.message : String(e);
function e9(e, t, n) {
	let r = [];
	for (let e = t[n]; e !== void 0;) e.kind === "loop" && r.unshift(e.loop), e = e.place.parent.kind === "row" ? t[e.place.parent.index] : void 0;
	return r.filter((t) => e.loops[t] !== void 0);
}
var t9 = class extends _ {
	static properties = {
		file: { attribute: !1 },
		selection: { attribute: !1 },
		arrival: { attribute: !1 },
		loops: { state: !0 }
	};
	static get styles() {
		return [v5, a(C7)];
	}
	#e = new vb(this);
	#t = {
		text: "",
		at: 0
	};
	#n = 0;
	constructor() {
		super(), this.file = u6, this.selection = i6, this.arrival = tb, this.loops = { kind: "loading" };
	}
	willUpdate(e) {
		e.has("file") && this.#r(this.file), (e.has("selection") || e.has("loops")) && this.#o();
	}
	updated(e) {
		let { loops: t, selection: n, arrival: r } = this;
		(e.has("arrival") || e.has("loops")) && r.kind !== "none" && t.kind === "loaded" && n.kind !== "none" && this.#n !== r.turn && (this.#n = r.turn, this.#y()?.focusRow(f5(t.tree, t.rows, n.segment)));
	}
	render() {
		let { file: e } = this;
		if (!d6(e)) return h``;
		let { summary: t } = e.facts;
		return h`<div class="left">
        <details open><summary>File facts <span class="version">${t.transactionSet} ${t.specVersion}</span></summary><slot></slot></details>
        <h2 id="outline">Outline</h2>
        ${this.#s()}
      </div>
      <div class="right">
        <ox-path-bar .steps=${this.#b()} @oxedi-path-step=${this.#C}></ox-path-bar>
        <oxedi-segment-detail part="detail" .file=${e} .selection=${this.selection} @oxedi-select=${this.#x} @oxedi-show=${this.#S}></oxedi-segment-detail>
      </div>`;
	}
	#r(e) {
		if (this.loops = { kind: "loading" }, this.#e.fileChanged(e), !d6(e)) return;
		let t = (t) => {
			this.file === e && (this.loops = t);
		};
		e.repository.loops().then((n) => t(n.kind === "read" ? this.#i(e, n.value) : n), (e) => t({
			kind: "failed",
			reason: E7(e)
		}));
	}
	#i(e, t) {
		let n = e.facts.segments.kind === "read" ? e.facts.segments.value : (t[0]?.last ?? -1) + 1, r = i5(t, n), i = n > 1500 ? l5(r) : /* @__PURE__ */ new Set();
		return {
			kind: "loaded",
			tree: r,
			closed: i,
			rows: c5(r, i)
		};
	}
	#a(e) {
		this.loops.kind === "loaded" && (this.loops = {
			...this.loops,
			closed: e,
			rows: c5(this.loops.tree, e)
		});
	}
	#o() {
		let { loops: e, selection: t } = this;
		if (e.kind !== "loaded" || t.kind === "none") return;
		let n = u5(e.tree, e.closed, t.segment);
		n.size !== e.closed.size && this.#a(n);
	}
	#s() {
		let { loops: e } = this;
		switch (e.kind) {
			case "loading": return h`<p class="note" role="status">Reading the loops of the file…</p>`;
			case "unavailable": return h`<p class="note">The engine does not read the loops of this file: ${e.reason}</p>`;
			case "failed": return w6(`The loops of the file were not read: ${e.reason}`);
			case "loaded": return this.#c(e.tree, e.rows);
		}
	}
	#c(e, t) {
		return h`<ox-virtual-list
      part="tree"
      label="Loops of the file"
      semantics="tree"
      row-height=${w7}
      .count=${t.length}
      .selected=${this.#l(e, t)}
      .treeItem=${(e) => this.#u(t, e)}
      .renderRow=${(n) => this.#d(e, t, n)}
      @oxedi-range-change=${(n) => this.#f(e, t, n.detail)}
      @oxedi-row-select=${(e) => this.#m(t, e.detail.index)}
      @keydown=${(n) => this.#_(e, t, n)}
      @click=${(e) => this.#h(t, e)}
    ></ox-virtual-list>`;
	}
	#l(e, t) {
		let { selection: n } = this;
		if (n.kind === "none") return { kind: "none" };
		let r = f5(e, t, n.segment);
		return t[r]?.kind === "segment" ? {
			kind: "row",
			index: r
		} : { kind: "none" };
	}
	#u(e, t) {
		let n = e[t];
		return n === void 0 ? {
			level: 1,
			position: 1,
			siblings: 1,
			expanded: "leaf"
		} : x5(n);
	}
	#d(e, t, n) {
		let r = t[n];
		return r === void 0 ? h`` : w5(e, r, (e) => mb(this.#e.cache, e));
	}
	#f(e, t, { first: n, last: r, shown: i }) {
		this.#p(t, n, r), this.dispatchEvent(rb(i.kind === "rows" ? {
			kind: "range",
			...o5(e, t, i.first, i.last)
		} : nb));
	}
	#p(e, t, n) {
		let r = e.slice(t, n + 1).flatMap((e) => e.kind === "segment" ? [e.segment] : []), i = 0;
		r.forEach((e, t) => {
			r[t + 1] !== e + 1 && (this.#e.shown(r[i] ?? e, e), i = t + 1);
		});
	}
	#m(e, t) {
		let n = e[t];
		n?.kind === "segment" && this.dispatchEvent(l6({
			kind: "segment",
			segment: n.segment
		}));
	}
	#h(e, t) {
		let n = t.target instanceof Element ? t.target.closest("[data-index]") : null, r = e[Number(n?.getAttribute("data-index"))];
		r?.kind === "loop" && this.#g(r.loop, r.open);
	}
	#g(e, t) {
		if (this.loops.kind !== "loaded") return;
		let n = new Set(this.loops.closed);
		t ? n.add(e) : n.delete(e), this.#a(n);
	}
	#_(e, t, n) {
		let r = n.target instanceof Element ? n.target.closest("[data-index]") : null, i = Number(r?.getAttribute("data-index")), a = t[i];
		if (!(a === void 0 || n.altKey || n.ctrlKey || n.metaKey)) {
			if ((n.key === "Enter" || n.key === " ") && a.kind === "loop") return this.#v(n, {
				kind: a.open ? "close" : "open",
				loop: a.loop
			});
			if (n.key === "ArrowLeft" || n.key === "ArrowRight") return this.#v(n, g5(t, i, n.key, 1));
			if (n.key.length === 1 && n.key !== " ") {
				let r = n.timeStamp;
				this.#t = {
					text: r - this.#t.at < T7 ? this.#t.text + n.key : n.key,
					at: r
				}, this.#v(n, _5(e, t, i, this.#t.text));
			}
		}
	}
	#v(e, t) {
		e.preventDefault(), t.kind === "focus" && this.#y()?.focusRow(t.index), (t.kind === "open" || t.kind === "close") && this.#g(t.loop, t.kind === "close");
	}
	#y() {
		return this.shadowRoot?.querySelector("ox-virtual-list") ?? void 0;
	}
	#b() {
		let { loops: e, selection: t } = this;
		if (e.kind !== "loaded" || t.kind === "none") return [];
		let n = f5(e.tree, e.rows, t.segment), r = e9(e.tree, e.rows, n).map((t) => ({
			level: e8(e.tree.loops[t]?.depth ?? 0),
			label: b5(e.tree.loops[t])
		}));
		return [...r, {
			level: e8(r.length),
			label: `segment ${t.segment}`
		}];
	}
	#x = (e) => {
		e.stopPropagation(), this.dispatchEvent(l6(e.detail.selection));
	};
	#S = (e) => {
		e.stopPropagation(), this.dispatchEvent(eb(e.detail.view, e.detail.selection));
	};
	#C = (e) => {
		let { loops: t, selection: n } = this;
		if (t.kind !== "loaded" || n.kind === "none") return;
		let r = e9(t.tree, t.rows, f5(t.tree, t.rows, n.segment))[e.detail.index], i = t.rows.findIndex((e) => e.kind === "loop" && e.loop === r);
		i >= 0 && this.#y()?.focusRow(i);
	};
}, n9 = {
	id: T6,
	label: "Loops",
	count: () => h6,
	render: ({ file: e, selection: t, facts: n, arrival: r }) => (customElements.get("oxedi-segment-detail") || customElements.define("oxedi-segment-detail", S7), customElements.get("oxedi-loops-view") || customElements.define("oxedi-loops-view", t9), h`<oxedi-loops-view .file=${e} .selection=${t} .arrival=${r}>${n}</oxedi-loops-view>`)
}, r9 = /* @__PURE__ */ new Map([
	["ArrowDown", (e) => ({
		...e,
		row: e.row + 1
	})],
	["ArrowUp", (e) => ({
		...e,
		row: e.row - 1
	})],
	["ArrowRight", (e) => ({
		...e,
		column: e.column + 1
	})],
	["ArrowLeft", (e) => ({
		...e,
		column: e.column - 1
	})],
	["PageDown", (e, { page: t }) => ({
		...e,
		row: e.row + t
	})],
	["PageUp", (e, { page: t }) => ({
		...e,
		row: e.row - t
	})],
	["Home", (e) => ({
		...e,
		column: 0
	})],
	["End", (e, { columns: t }) => ({
		...e,
		column: t - 1
	})]
]), i9 = /* @__PURE__ */ new Map([["Home", () => ({
	row: -1,
	column: 0
})], ["End", (e, { rows: t, columns: n }) => ({
	row: t - 1,
	column: n - 1
})]]), a9 = (e, t, n) => Math.min(Math.max(e, t), n);
function o9(e, t, n, r) {
	let i = (t ? i9.get(e) : void 0) ?? r9.get(e);
	if (i === void 0 || r.columns === 0) return {
		handled: !1,
		to: n
	};
	let a = i(n, r);
	return {
		handled: !0,
		to: {
			row: a9(a.row, -1, r.rows - 1),
			column: a9(a.column, 0, r.columns - 1)
		}
	};
}
// src/components/ox-data-grid/ox-data-grid.ts
var s9 = 8, [c9, l9] = [6, 200], u9 = {
	text: 40,
	wide: 160
}, d9 = class extends _ {
	static properties = {
		columns: { attribute: !1 },
		rowCount: { attribute: !1 },
		cell: { attribute: !1 },
		label: {},
		rowHeight: {
			type: Number,
			attribute: "row-height"
		},
		offset: { state: !0 },
		viewport: { state: !0 },
		active: { state: !0 }
	};
	static styles = a(":host{min-height:0;font-family:var(--ox-font-mono);color:var(--ox-text);font-size:12.5px;display:block}:host([hidden]){display:none}[part=viewport]{box-sizing:border-box;overscroll-behavior:contain;height:100%;overflow:auto}.head,.row{grid-template-columns:var(--ox-grid-columns);min-width:max-content;display:grid}.head{z-index:1;background:var(--ox-surface);border-bottom:1px solid var(--ox-line);position:sticky;top:0}.rows{min-width:max-content;position:relative}.row{height:var(--ox-grid-row);position:absolute;left:0;right:0}.row:hover{background:var(--ox-surface)}[role=gridcell],[role=columnheader]{box-sizing:border-box;padding:0 var(--ox-space-3);white-space:nowrap;text-overflow:ellipsis;overflow:hidden}[role=gridcell]{line-height:var(--ox-grid-row);border-bottom:1px solid color-mix(in srgb, var(--ox-line) 60%, transparent)}[role=columnheader]{padding-block:var(--ox-space-1);flex-direction:column;font-weight:600;display:flex}.detail{color:var(--ox-text-muted);font-size:10.5px;font-weight:400}.end{text-align:end;align-items:flex-end}[tabindex=\"0\"]:focus-visible{outline:2px solid var(--ox-focus-ring);outline-offset:-2px}");
	widths = "";
	chars = [];
	focusing = !1;
	resizes = new ResizeObserver(([e]) => {
		this.viewport = e?.contentRect.height ?? 0;
	});
	unnamed = new St("<ox-data-grid> has no label: name the grid, as label=\"Result\"");
	constructor() {
		super(), this.columns = [], this.rowCount = 0, this.cell = () => "", this.label = "", this.rowHeight = 26, this.offset = 0, this.viewport = 0, this.active = {
			row: -1,
			column: 0
		};
	}
	disconnectedCallback() {
		super.disconnectedCallback(), this.resizes.disconnect();
	}
	firstUpdated() {
		let e = this.box();
		e !== void 0 && this.resizes.observe(e);
	}
	willUpdate(e) {
		Number.isSafeInteger(this.rowCount) && this.rowCount >= 0 || (this.rowCount = 0), (e.has("columns") || e.has("rowCount") || e.has("cell")) && (this.chars = this.columns.map((e, t) => this.widthOf(t)), this.widths = this.chars.map((e) => `${e}ch`).join(" "), this.active = {
			row: Math.min(this.active.row, this.rowCount - 1),
			column: Math.min(this.active.column, Math.max(this.columns.length - 1, 0))
		});
	}
	updated() {
		this.unnamed.check(this.label === ""), this.focusing && (this.focusing = !1, this.shadowRoot?.querySelector("[tabindex=\"0\"]")?.focus());
	}
	render() {
		let e = xx(bx({
			count: this.rowCount,
			rowHeight: this.rowHeight,
			offset: this.offset,
			viewport: this.viewport - this.rowHeight,
			overscan: s9
		}), this.active.row, this.rowCount);
		return h`<div part="viewport" role="grid" aria-label=${this.label || g} aria-readonly="true" aria-rowcount=${this.rowCount + 1}
      aria-colcount=${this.columns.length} style=${vx({
			"--ox-grid-columns": this.widths,
			"--ox-grid-row": `${this.rowHeight}px`
		})}
      @scroll=${this.scrolled} @keydown=${this.keyed} @click=${this.clicked}>
      <div role="row" class="head" aria-rowindex="1">${this.columns.map((e, t) => this.header(e, t))}</div>
      <div class="rows" role="rowgroup" style=${vx({ height: `${this.rowCount * this.rowHeight}px` })}>
        ${hx(e, (e) => e, (e) => this.row(e))}
      </div>
    </div>`;
	}
	header({ name: e, detail: t, align: n }, r) {
		return h`<div role="columnheader" class=${n} data-row="-1" data-column=${r} aria-colindex=${r + 1} tabindex=${this.tabOf(-1, r)}>
      <span class="name">${e}</span> <span class="detail">${t}</span>
    </div>`;
	}
	row(e) {
		return h`<div role="row" class="row" aria-rowindex=${e + 2} style=${vx({ top: `${e * this.rowHeight}px` })}>
      ${this.columns.map((t, n) => this.gridCell(e, n, this.cell(e, n)))}
    </div>`;
	}
	gridCell(e, t, n) {
		let r = n.length + 2 > (this.chars[t] ?? 0);
		return h`<div role="gridcell" class=${this.columns[t]?.align ?? "start"} data-row=${e} data-column=${t} aria-colindex=${t + 1} tabindex=${this.tabOf(e, t)} title=${r ? n : g}>${n}</div>`;
	}
	tabOf(e, t) {
		return e === this.active.row && t === this.active.column ? 0 : -1;
	}
	widthOf(e) {
		let { name: t, detail: n, fit: r } = this.columns[e] ?? {
			name: "",
			detail: "",
			fit: "text"
		}, i = Math.max(t.length, n.length);
		for (let t = 0; t < Math.min(this.rowCount, l9); t += 1) i = Math.max(i, this.cell(t, e).length);
		return Math.min(Math.max(i + 2, c9), u9[r]);
	}
	box() {
		let e = this.shadowRoot?.querySelector("[part=\"viewport\"]");
		return e instanceof HTMLElement ? e : void 0;
	}
	scrolled = () => {
		this.offset = this.box()?.scrollTop ?? 0;
	};
	clicked = (e) => {
		let t = e.target instanceof Element ? e.target.closest("[data-row]") : null, [n, r] = [Number(t?.getAttribute("data-row")), Number(t?.getAttribute("data-column"))];
		t !== null && Number.isSafeInteger(n) && Number.isSafeInteger(r) && this.activate({
			row: n,
			column: r
		});
	};
	keyed = (e) => {
		let t = Math.max(Math.floor(this.viewport / this.rowHeight) - 2, 1), { handled: n, to: r } = o9(e.key, e.ctrlKey || e.metaKey, this.active, {
			rows: this.rowCount,
			columns: this.columns.length,
			page: t
		});
		n && (e.preventDefault(), this.activate(r));
	};
	activate(e) {
		this.active = e, this.focusing = !0;
		let t = this.box();
		t === void 0 || e.row < 0 || (t.scrollTop = Sx(e.row, this.rowHeight, t.scrollTop, this.viewport - this.rowHeight), this.offset = t.scrollTop);
	}
};
customElements.get("ox-data-grid") || customElements.define("ox-data-grid", d9);
// src/components/ox-sql-editor/ox-sql-editor.ts
var f9 = class extends _ {
	static properties = {
		value: {},
		label: {},
		placeholder: {}
	};
	static styles = a(":host{min-height:120px;display:block}:host([hidden]){display:none}textarea{box-sizing:border-box;width:100%;height:100%;min-height:inherit;padding:var(--ox-space-3);resize:vertical;font-family:var(--ox-font-mono);tab-size:2;color:var(--ox-text);background:var(--ox-surface);border:1px solid var(--ox-line-strong);border-radius:var(--ox-radius-lg);margin:0;font-size:13px;line-height:21px}textarea::placeholder{color:var(--ox-text-muted)}textarea:focus-visible{outline:2px solid var(--ox-focus-ring);outline-offset:1px}");
	unnamed = new St("<ox-sql-editor> has no label: name the editor, as label=\"SQL statement\"");
	constructor() {
		super(), this.value = "", this.label = "", this.placeholder = "";
	}
	updated() {
		this.unnamed.check(this.label === "");
	}
	render() {
		return h`<textarea part="input" aria-label=${this.label || g} placeholder=${this.placeholder || g} spellcheck="false" autocapitalize="off"
      autocomplete="off" .value=${this.value} @input=${this.changed} @keydown=${this.keyed}></textarea>`;
	}
	focus() {
		this.shadowRoot?.querySelector("textarea")?.focus();
	}
	changed = (e) => {
		e.target instanceof HTMLTextAreaElement && (this.value = e.target.value, this.announce("oxedi-statement-change"));
	};
	keyed = (e) => {
		e.stopPropagation(), e.key === "Enter" && (e.ctrlKey || e.metaKey) && (e.preventDefault(), this.announce("oxedi-run"));
	};
	announce(e) {
		this.dispatchEvent(new CustomEvent(e, {
			detail: { statement: this.value },
			bubbles: !0,
			composed: !0
		}));
	}
};
customElements.get("ox-sql-editor") || customElements.define("ox-sql-editor", f9);
// src/oxedi-viewer/views/sql/schema-list.ts
var p9 = /^(?!(?:group|end)$)[a-z_][a-z0-9_]*$/i, m9 = (e) => p9.test(e) ? e : `"${e.replaceAll("\"", "\"\"")}"`, h9 = (e) => e.replace(/^STRUCT\(.*\)/, "STRUCT"), g9 = (e) => e.kind === "count" ? h` <span class="rows">${e.rows.toLocaleString("en-US")}</span>` : "", _9 = ({ name: e, type: t }) => h`<li><span>${m9(e)}</span> <span class="type" title=${t}>${h9(t)}</span></li>`, v9 = (e) => h`<ul class="tables">
  ${e.map(({ name: e, rows: t, columns: n }) => h`<li>
      <details>
        <summary><span class="table">${m9(e)}</span>${g9(t)}</summary>
        <ul class="columns">${n.map(_9)}</ul>
      </details>
    </li>`)}
</ul>`, y9 = ({ rows: e }) => e.kind === "count" && e.rows === 0;
function b9(e) {
	return e.length === 0 ? "" : h`<details class="empty">
    <summary>${e.length} ${e.length === 1 ? "table" : "tables"} with no rows in this file</summary>
    ${v9(e)}
  </details>`;
}
function x9(e) {
	switch (e.kind) {
		case "loading": return h`<p class="note" role="status">Reading which tables the file has…</p>`;
		case "failed": return w6(`The tables of the file were not listed: ${e.reason}`);
		case "read": return h`${v9(e.schema.tables.filter((e) => !y9(e)))} ${b9(e.schema.tables.filter(y9))}
        ${e.schema.unavailable.map(({ name: e, reason: t }) => h`<p class="note">${e} cannot be read for this file: ${t}</p>`)}`;
	}
}
// src/oxedi-viewer/views/sql/examples.ts
var S9 = [
	{
		label: "Claims and their payment",
		reads: { claims: [
			"claim_id",
			"claim_status",
			"charge_amount",
			"payment_amount"
		] },
		statement: "SELECT claim_id, claim_status, charge_amount, payment_amount,\n       charge_amount - payment_amount AS unpaid\nFROM claims\nORDER BY unpaid DESC"
	},
	{
		label: "Adjustments by reason",
		reads: { adjustments: [
			"group_code",
			"reason_code",
			"amount"
		] },
		statement: "SELECT group_code, reason_code, count(*) AS adjustments, sum(amount) AS total\nFROM adjustments\nGROUP BY ALL\nORDER BY total DESC"
	},
	{
		label: "Claims and their charge",
		reads: { 2300: [
			"segment",
			"claim_information_clm01",
			"claim_information_clm02"
		] },
		statement: "SELECT segment, claim_information_clm01 AS claim_id,\n       claim_information_clm02 AS charge_amount\nFROM \"2300\"\nORDER BY charge_amount DESC"
	},
	{
		label: "Service lines and their claim",
		reads: {
			2300: ["row", "claim_information_clm01"],
			2400: [
				"segment",
				"2300",
				"professional_service_sv101_02",
				"professional_service_sv102"
			]
		},
		statement: "SELECT s.segment, c.claim_information_clm01 AS claim_id,\n       s.professional_service_sv101_02 AS procedure_code,\n       s.professional_service_sv102 AS charge_amount\nFROM \"2400\" AS s\nJOIN \"2300\" AS c ON s.\"2300\" = c.\"row\"\nORDER BY s.segment"
	}
], C9 = {
	label: "Segments with diagnostics",
	reads: {
		diagnostics: [
			"segment",
			"level",
			"rule",
			"datum"
		],
		segments: ["segment", "id"]
	},
	statement: "SELECT d.segment, s.id, d.level, d.rule, d.datum\nFROM diagnostics AS d\nJOIN segments AS s USING (segment)\nORDER BY d.segment"
}, w9 = ({ tables: e }, { reads: t }) => Object.entries(t).every(([t, n]) => {
	let r = e.find((e) => e.name === t)?.columns.map((e) => e.name) ?? [];
	return n.every((e) => r.includes(e));
}), T9 = ({ rows: e }) => e.kind === "count" ? e.rows : 0;
function E9(e, t, n = "") {
	let r = /* @__PURE__ */ new Set([
		"row",
		"segment",
		...e.references.map(({ column: e }) => e)
	]);
	return e.columns.filter(({ name: e }) => !r.has(e)).slice(0, t).map(({ name: e }) => `${n}${m9(e)}`);
}
var eS = (e, t) => e.reduce((e, n) => e[0] === void 0 || t(n) > t(e[0]) ? [n] : e, []), tS = (e) => ({
	label: `Rows of ${e.name}`,
	statement: `SELECT ${["\"row\"", ...E9(e, 6)].join(", ")}
FROM ${m9(e.name)}
ORDER BY "row"`
});
function nS(e, t) {
	let n = e.references.at(-1), r = t.find(({ name: e }) => e === n?.table);
	if (n === void 0 || r === void 0) return [];
	let i = [
		...E9(r, 2, "parent."),
		"child.\"row\"",
		...E9(e, 3, "child.")
	].join(", "), a = `LEFT JOIN ${m9(r.name)} AS parent ON child.${m9(n.column)} = parent."row"`;
	return [{
		label: `${e.name} joined to ${r.name}`,
		statement: `SELECT ${i}
FROM ${m9(e.name)} AS child
${a}
ORDER BY child."row"`
	}];
}
function rS(e) {
	let t = e.columns.find(({ type: e }) => e.endsWith("[]"));
	return t === void 0 ? [] : [{
		label: `Repetitions of ${t.name}`,
		statement: `SELECT "row", unnest(${m9(t.name)}, recursive := true)
FROM ${m9(e.name)}`
	}];
}
function iS({ tables: e }) {
	let t = new Set(e.flatMap(({ references: e }) => e.map(({ table: e }) => e))), n = e.filter((e) => T9(e) > 0 && (e.references.length > 0 || t.has(e.name))), r = n.filter(({ references: e }) => e.length > 0);
	return [
		...eS(n, T9).map(tS),
		...eS(r.filter(({ name: e }) => t.has(e)), ({ references: e }) => e.length).flatMap((t) => nS(t, e)),
		...eS(r.filter(({ name: e }) => !t.has(e)), T9).flatMap((t) => nS(t, e)),
		...n.flatMap(rS).slice(0, 1)
	];
}
var aS = (e) => [
	...S9.filter((t) => w9(e, t)),
	...iS(e),
	...[C9].filter((t) => w9(e, t))
].map(({ label: e, statement: t }) => ({
	label: e,
	statement: t
})), oS = (e) => e.endsWith("[]") || e.startsWith("STRUCT") ? "wide" : "text", sS = /^(TINYINT|SMALLINT|INTEGER|BIGINT|HUGEINT|UTINYINT|USMALLINT|UINTEGER|UBIGINT|FLOAT|DOUBLE|DECIMAL)/, cS = (e) => `\\x${e.toString(16).padStart(2, "0").toUpperCase()}`, lS = (e) => e >= 32 && e < 127 ? String.fromCharCode(e) : cS(e), uS = ([e, t]) => `'${e}': ${dS(t)}`;
function dS(e) {
	return e === null ? "NULL" : typeof e == "object" ? e instanceof Uint8Array ? Array.from(e, lS).join("") : Array.isArray(e) ? `[${e.map(dS).join(", ")}]` : `{${Object.entries(e).map(uS).join(", ")}}` : String(e);
}
var fS = ({ name: e, type: t, cells: n }) => ({
	name: e,
	detail: n.kind === "read" ? h9(t) : `${h9(t)} · not shown`,
	align: sS.test(t) ? "end" : "start",
	fit: oS(t)
});
function pS({ columns: e }, t, n) {
	let r = e[n]?.cells, i = r?.kind === "read" ? r.value[t] : void 0;
	return i === void 0 ? "" : dS(i);
}
function mS({ rowCount: e, extent: t }, n) {
	let r = `${e.toLocaleString("en-US")} ${e === 1 ? "row" : "rows"}`, i = `in ${Math.round(n).toLocaleString("en-US")} ms`;
	return t.kind === "cut" ? `The first ${r} ${i}; the result has more and was cut there` : `${r} ${i}`;
}
var hS = ({ columns: e }) => e.flatMap(({ cells: e }) => e.kind === "unavailable" ? [e.reason] : []), gS = (e) => /[",\r\n]/.test(e) ? `"${e.replaceAll("\"", "\"\"")}"` : e;
function _S({ columns: e }, t, n) {
	let r = e[n]?.cells, i = r?.kind === "read" ? r.value[t] : void 0;
	return i == null ? "" : gS(dS(i));
}
function vS(e) {
	let t = [e.columns.map(({ name: e }) => gS(e)).join(",")];
	for (let n = 0; n < e.rowCount; n += 1) t.push(e.columns.map((t, r) => _S(e, n, r)).join(","));
	return `${t.join("\r\n")}\r
`;
}
// src/oxedi-viewer/views/sql/sql-view.css?inline
var yS = ":host{height:100%;min-height:0;display:block}.sql{grid-template-columns:240px minmax(0,1fr);height:100%;display:grid}.side{padding:var(--ox-space-3);background:var(--ox-surface);border-right:1px solid var(--ox-line);font-size:12.5px;overflow:auto}h2{margin:0 0 var(--ox-space-1-5);letter-spacing:.04em;text-transform:uppercase;color:var(--ox-text-muted);font-size:11px;font-weight:600}.tables,.columns{margin:0 0 var(--ox-space-4);font-family:var(--ox-font-mono);padding:0;font-size:12px;list-style:none}.columns{margin:0 0 var(--ox-space-1) var(--ox-space-3)}summary,.columns li{justify-content:space-between;gap:var(--ox-space-2);padding:3px var(--ox-space-1);display:flex}summary{cursor:pointer}.table{font-weight:700}.table,.columns span:first-child{overflow-wrap:anywhere}.type{flex:none}.empty{margin-bottom:var(--ox-space-4)}.empty>summary{color:var(--ox-text-muted)}.empty .tables{margin:0 0 0 var(--ox-space-2)}.rows,.type{color:var(--ox-text-muted)}.examples{align-items:stretch;gap:var(--ox-space-1);flex-direction:column;display:flex}.main{min-width:0;min-height:0;padding:var(--ox-space-4) var(--ox-space-4) 0;background:var(--ox-surface-1);flex-direction:column;display:flex}.bar{justify-content:flex-end;align-items:center;gap:var(--ox-space-2);padding:var(--ox-space-2) 0;color:var(--ox-text-muted);font-size:12px;display:flex}.where{margin-right:auto}kbd{font-family:var(--ox-font-mono);font-size:11px}.result{flex-direction:column;flex:1;min-height:0;display:flex}.result ox-data-grid{margin-bottom:var(--ox-space-4);border:1px solid var(--ox-line);border-radius:var(--ox-radius-lg);flex:1}.note{margin:var(--ox-space-1) 0;color:var(--ox-text-muted)}.refusal{margin:var(--ox-space-1) 0;padding:var(--ox-space-2) var(--ox-space-3);font-family:var(--ox-font-mono);white-space:pre-wrap;color:var(--ox-text);background:var(--ox-error-bg);border-radius:var(--ox-radius-lg);font-size:12px;overflow:auto}@media (width<=900px){.sql{grid-template-columns:minmax(0,1fr)}.side{display:none}}", bS = { kind: "idle" }, xS = "sql", SS = (e) => e.kind === "read" ? aS(e.schema) : [], CS = (e, t) => e === "" ? SS(t)[0]?.statement ?? "" : e, wS = (e) => e instanceof Error ? e.message : String(e);
function TS(e) {
	let t = URL.createObjectURL(new Blob([vS(e)], { type: "text/csv;charset=utf-8" }));
	Object.assign(document.createElement("a"), {
		href: t,
		download: "result.csv"
	}).click(), setTimeout(() => URL.revokeObjectURL(t));
}
var ES = class extends _ {
	static properties = {
		file: { attribute: !1 },
		memory: { attribute: !1 },
		statement: { state: !0 },
		tables: { state: !0 },
		run: { state: !0 }
	};
	static get styles() {
		return a(yS);
	}
	constructor() {
		super(), this.file = u6, this.memory = new _6(), this.statement = "", this.tables = { kind: "loading" }, this.run = bS;
	}
	willUpdate(e) {
		if (e.has("memory")) {
			let e = this.memory.text(xS);
			this.statement = e.kind === "kept" ? e.text : "";
		}
		e.has("tables") && (this.statement = CS(this.statement, this.tables)), e.has("statement") && this.memory.keep(xS, this.statement), e.has("file") && (this.run.kind === "running" && this.run.running.cancel(), this.run = bS, this.tables = { kind: "loading" }, this.#r());
	}
	render() {
		return h`<div class="sql">
      <div class="side">
        <h2>Tables</h2>
        ${x9(this.tables)}
        <h2>Examples</h2>
        <div class="examples">${SS(this.tables).map(({ label: e, statement: t }) => h`<ox-button size="sm" title=${e} @click=${() => this.statement = t}>${e}</ox-button>`)}</div>
      </div>
      <div class="main">
        <ox-sql-editor label="SQL statement" .value=${this.statement}
          @oxedi-statement-change=${(e) => this.statement = e.detail.statement}
          @oxedi-run=${() => this.#i()}></ox-sql-editor>
        ${this.#e()}
        <div class="result">${this.#t()}</div>
      </div>
    </div>`;
	}
	#e() {
		let { run: e } = this, t = e.kind === "answered" && e.answer.kind === "rows" && e.answer.rowCount > 0 ? e.answer : void 0;
		return h`<div class="bar">
      <span class="where">DuckDB, in this page</span>
      ${t === void 0 ? "" : h`<ox-button size="sm" @click=${() => TS(t)}>Export CSV</ox-button>`}
      ${e.kind === "running" ? h`<ox-button size="sm" @click=${() => e.running.cancel()}>Cancel</ox-button>` : h`<ox-button size="sm" variant="primary" ?disabled=${this.statement.trim() === ""} @click=${() => this.#i()}>Run <kbd>Ctrl Enter</kbd></ox-button>`}
    </div>`;
	}
	#t() {
		let { run: e } = this;
		switch (e.kind) {
			case "idle": return h`<p class="note">Write a statement over the tables beside it, then run it with Run or Control+Enter.</p>`;
			case "running": return h`<p class="note" role="status">Running the statement…</p>`;
			case "failed": return w6(`The statement did not run: ${e.reason}`);
			case "answered": return this.#n(e.answer, e.milliseconds);
		}
	}
	#n(e, t) {
		switch (e.kind) {
			case "cancelled": return h`<p class="note" role="status">The statement was cancelled.</p>`;
			case "refused": return h`<pre class="refusal" role="alert">${e.message}</pre>`;
			case "rows": return h`<p class="note" role="status">${mS(e, t)}</p>
          ${hS(e).map((e) => h`<p class="note">A column is not shown: ${e}</p>`)}
          ${e.columns.length === 0 ? "" : h`<ox-data-grid label="Result" .columns=${e.columns.map(fS)} .rowCount=${e.rowCount}
                .cell=${(t, n) => pS(e, t, n)}></ox-data-grid>`}`;
		}
	}
	#r() {
		let { file: e } = this;
		d6(e) && e.repository.schema().then((t) => {
			this.file === e && (this.tables = {
				kind: "read",
				schema: t
			});
		}, (t) => {
			this.file === e && (this.tables = {
				kind: "failed",
				reason: wS(t)
			});
		});
	}
	#i() {
		let { file: e, statement: t } = this;
		if (!d6(e) || this.run.kind === "running" || t.trim() === "") return;
		let n = performance.now(), r = e.repository.freeQuery(t);
		this.run = {
			kind: "running",
			running: r
		}, r.answer.then((t) => this.#a(e, {
			kind: "answered",
			answer: t,
			milliseconds: performance.now() - n
		}), (t) => this.#a(e, {
			kind: "failed",
			reason: wS(t)
		}));
	}
	#a(e, t) {
		this.file === e && (this.run = t, this.#r());
	}
}, eC = {
	id: xS,
	label: "SQL",
	count: () => h6,
	render: ({ file: e, memory: t }) => (customElements.get("oxedi-sql-view") || customElements.define("oxedi-sql-view", ES), h`<oxedi-sql-view .file=${e} .memory=${t}></oxedi-sql-view>`)
};
// src/oxedi-viewer/views/text/text-view.ts
function tC(e) {
	if (e.kind !== "row") return e;
	let { id: t, text: n } = e.row;
	return n.kind === "shown" ? {
		kind: "shown",
		id: t,
		text: n.text
	} : {
		kind: "hidden",
		id: t
	};
}
var nC = (e) => e.kind === "named" ? e.id : "";
function rC(e) {
	switch (e.kind) {
		case "pending": return h`<span class="note">Reading this part of the file…</span>`;
		case "failed": return h`<span class="note">This part of the file was not read: ${e.reason}</span>`;
		case "shown": return h`<span class="text">${e.text}</span>`;
		case "hidden": return h`<span class="id">${nC(e.id)}</span><span class="note">text hidden while masked</span>`;
	}
}
var iC = (e) => e.kind === "none" ? { kind: "none" } : {
	kind: "row",
	index: e.segment
}, aC = class extends _ {
	static properties = {
		file: { attribute: !1 },
		selection: { attribute: !1 },
		arrival: { attribute: !1 }
	};
	static styles = a(":host{height:100%;min-height:0;display:block}[part=text-view]{background:var(--ox-surface-1);height:100%;min-height:0;font-family:var(--ox-font-mono);font-size:var(--ox-text-control)}[part=text-view]>[role=option]{white-space:pre}[part=text-view] .num{box-sizing:border-box;width:72px;padding-right:var(--ox-space-3);color:var(--ox-text-faint);text-align:right;-webkit-user-select:none;user-select:none;flex:none}[part=text-view] .text{min-width:0}[part=text-view] .id{padding-right:var(--ox-space-2)}[part=text-view] .note{color:var(--ox-text-muted);font-family:var(--ox-font-sans);font-style:italic}.empty{box-sizing:border-box;height:100%;padding:var(--ox-space-6);color:var(--ox-text-muted);place-items:center;margin:0;display:grid}");
	#e = new vb(this);
	constructor() {
		super(), this.file = u6, this.selection = i6, this.arrival = tb;
	}
	willUpdate(e) {
		e.has("file") && this.#e.fileChanged(this.file);
	}
	updated(e) {
		e.has("arrival") && this.arrival.kind !== "none" && this.selection.kind !== "none" && this.shadowRoot?.querySelector("ox-virtual-list")?.focusRow(this.selection.segment);
	}
	render() {
		let { file: e } = this;
		return d6(e) ? p6(e.facts.segments, (e) => this.#n(e), (e) => h`<p class="empty">The segments of the file were not read: ${e}</p>`) : g;
	}
	#t({ first: e, last: t, shown: n }) {
		this.#e.shown(e, t), this.dispatchEvent(rb(n.kind === "rows" ? {
			kind: "range",
			first: n.first,
			last: n.last
		} : nb));
	}
	#n(e) {
		let t = this.#e.cache;
		return h`<ox-virtual-list
      part="text-view"
      label="Segments of the file"
      row-height="21"
      .count=${e}
      .selected=${iC(this.selection)}
      .renderRow=${(e) => h`<span class="num">${e}</span>${rC(tC(mb(t, e)))}`}
      @oxedi-range-change=${(e) => this.#t(e.detail)}
      @oxedi-row-select=${(e) => this.dispatchEvent(l6({
			kind: "segment",
			segment: e.detail.index
		}))}
    ></ox-virtual-list>`;
	}
}, oC = {
	id: E6,
	label: "Text",
	count: () => h6,
	render: ({ file: e, selection: t, arrival: n }) => h`<oxedi-text-view .file=${e} .selection=${t} .arrival=${n}></oxedi-text-view>`
};
customElements.get("oxedi-text-view") || customElements.define("oxedi-text-view", aC);
// src/oxedi-viewer/views/index.ts
var sC = [
	n9,
	tx,
	oC,
	eC
], cC = "loops", lC = (e, t) => sC.find((t) => t.id === e)?.id ?? t, uC = a("[part=drop-veil]{z-index:1;background:color-mix(in srgb, var(--ox-surface) 82%, transparent);place-items:center;display:grid;position:absolute;inset:0}[part=drop-veil]>div{padding:var(--ox-space-6);border:2px dashed var(--ox-accent);border-radius:var(--ox-radius-lg);background:var(--ox-surface-1);font-size:var(--ox-text-lg);font-weight:var(--ox-weight-strong);pointer-events:none}");
function dC({ onLeave: e, onFiles: t }) {
	return h`<div part="drop-veil" @dragover=${(e) => e.preventDefault()} @dragleave=${e} @drop=${(e) => {
		e.preventDefault(), t([...e.dataTransfer?.files ?? []]);
	}}>
    <div>Release to read it here</div>
  </div>`;
}
// src/components/ox-badge/ox-badge.ts
var fC = ["filled", "plain"], pC = class extends _ {
	static properties = {
		count: {
			type: Number,
			reflect: !0
		},
		tone: { reflect: !0 },
		variant: { reflect: !0 },
		unit: {}
	};
	static styles = [
		bb,
		Ct,
		a(":host{--ox-badge-fg:var(--ox-tone-fg);--ox-badge-bg:var(--ox-tone-bg);--ox-badge-pad:var(--ox-space-1-5);--ox-badge-weight:var(--ox-weight-medium);font-family:var(--ox-font-mono);font-size:var(--ox-text-xs);white-space:nowrap;display:inline}:host([hidden]){display:none}:host([variant=plain]){--ox-badge-bg:transparent;--ox-badge-pad:0;--ox-badge-weight:var(--ox-weight-regular)}:host([variant=plain][tone=neutral]){--ox-badge-fg:var(--ox-text-faint)}[part=badge]{padding:0 var(--ox-badge-pad);border-radius:var(--ox-radius-full);background:var(--ox-badge-bg);color:var(--ox-badge-fg);font-weight:var(--ox-badge-weight)}@media (forced-colors:active){:host([variant=filled]) [part=badge]{outline:1px solid #0000}}")
	];
	unnamed = new St("<ox-badge> shows a bare number to screen readers: set its unit, as unit=\"errors\"");
	constructor() {
		super(), this.count = 0, this.tone = "neutral", this.variant = "filled", this.unit = "";
	}
	willUpdate() {
		Number.isSafeInteger(this.count) && this.count >= 0 || (this.count = 0), this.tone = xt(this.tone, yb, "neutral"), this.variant = xt(this.variant, fC, "filled");
	}
	updated() {
		this.unnamed.check(this.variant === "filled" && this.unit === "");
	}
	render() {
		let e = this.variant === "filled" ? "visually-hidden" : "", t = this.unit === "" ? g : h`<span part="unit" class=${e}> ${this.unit}</span>`;
		return h`<span part="badge">${new Intl.NumberFormat().format(this.count)}${t}</span>`;
	}
};
customElements.get("ox-badge") || customElements.define("ox-badge", pC);
// src/components/ox-tabs/ox-tabs.ts
var mC = class extends _ {
	static properties = { name: { reflect: !0 } };
	constructor() {
		super(), this.name = "";
	}
}, hC = class extends mC {
	static properties = {
		...mC.properties,
		disabled: {
			type: Boolean,
			reflect: !0
		}
	};
	static styles = a(":host{padding:0 var(--ox-space-3);border-radius:var(--ox-radius-md);color:var(--ox-text-muted);font-weight:var(--ox-weight-medium);white-space:nowrap;cursor:pointer;flex:none;align-items:center;display:inline-flex}:host([hidden]){display:none}[part=tab]{align-items:center;gap:var(--ox-space-1-5);display:inline-flex}:host(:hover:not([disabled])),:host([aria-selected=true]){color:var(--ox-text)}:host(:focus-visible){outline:2px solid var(--ox-focus-ring);outline-offset:-2px}:host([disabled]){color:var(--ox-text-faint);cursor:not-allowed}@media (forced-colors:active){:host([disabled]){color:graytext}}");
	constructor() {
		super(), this.disabled = !1;
	}
	render() {
		return h`<span part="tab"><slot></slot></span>`;
	}
}, gC = class extends mC {
	static styles = a(":host{min-height:0;display:block}:host([hidden]){display:none}[part=panel]{box-sizing:border-box;height:100%}");
	render() {
		return h`<div part="panel"><slot></slot></div>`;
	}
}, _C = 0;
function vC(e) {
	e.id === "" && (_C += 1, e.id = `ox-tabs-${_C}`);
}
var yC = (e, t, n) => n === void 0 ? e.removeAttribute(t) : e.setAttribute(t, n), bC = (e) => new Map(e.map((e) => [e.name, e]).reverse()), xC = (e) => !e.disabled && e.name !== "", SC = /* @__PURE__ */ new WeakSet();
function CC(e) {
	e.name === "" && !SC.has(e) && (SC.add(e), console.error("<ox-tab> has no name and cannot be selected: give it the name of its panel, as name=\"loops\""));
}
var wC = 16, TC = /* @__PURE__ */ new Map([
	["ArrowRight", (e, t) => (e + 1) % t],
	["ArrowLeft", (e, t) => (e - 1 + t) % t],
	["Home", () => 0],
	["End", (e, t) => t - 1]
]), EC = class extends _ {
	static properties = {
		selected: {
			reflect: !0,
			noAccessor: !0
		},
		label: { reflect: !0 }
	};
	static styles = a(":host{color:var(--ox-text);font-family:var(--ox-font-sans);font-size:var(--ox-text-md);flex-direction:column;display:flex}:host([hidden]){display:none}[part=bar]{gap:var(--ox-space-4);box-sizing:border-box;height:var(--ox-bar-h);padding:0 var(--ox-space-3);background:var(--ox-surface);box-shadow:inset 0 -1px 0 var(--ox-line);flex:none;align-items:center;display:flex}[part=tablist]{align-self:stretch;gap:calc(var(--ox-space-1) / 2);scrollbar-width:none;min-width:0;scroll-padding-inline:var(--ox-space-6);flex:0 auto;display:flex;position:relative;overflow-x:auto}[part=tablist]:is(.more-left,.more-right){mask-image:linear-gradient(to right, transparent, var(--ox-text) var(--ox-tabs-fade-left,0px), var(--ox-text) calc(100% - var(--ox-tabs-fade-right,0px)), transparent)}[part=tablist].more-left{--ox-tabs-fade-left:var(--ox-space-6)}[part=tablist].more-right{--ox-tabs-fade-right:var(--ox-space-6)}::slotted([slot=end]){flex:none;margin-left:auto}[part=ink]{bottom:0;left:calc(var(--ox-tabs-ink-x,0px) + var(--ox-space-2));width:calc(var(--ox-tabs-ink-w,0px) - 2 * var(--ox-space-2));border-radius:var(--ox-radius-sm) var(--ox-radius-sm) 0 0;background:var(--ox-accent);pointer-events:none;height:2px;position:absolute}@media (prefers-reduced-motion:no-preference){[part=ink].slides{transition:left var(--ox-motion-slide) var(--ox-motion-ease), width var(--ox-motion-slide) var(--ox-motion-ease)}}@media (forced-colors:active){[part=bar]{border-bottom:1px solid canvastext}[part=ink]{forced-color-adjust:none;background:highlight}[part=tablist]:is(.more-left,.more-right){mask-image:none}}::slotted(ox-tab-panel){flex:auto;min-height:0}");
	shown = "";
	asked = "";
	inkTab;
	inkWasUnder;
	resizes = new ResizeObserver(() => this.placeInk());
	wheel = {
		handleEvent: (e) => tw(e),
		passive: !1
	};
	observer = new MutationObserver((e) => {
		e.some((e) => e.target === this || e.target.parentNode === this) && this.wire();
	});
	constructor() {
		super(), this.label = "Views", this.addEventListener("click", (e) => this.choose(this.tabOf(e))), this.addEventListener("keydown", (e) => this.onKeydown(e));
	}
	get selected() {
		return this.shown;
	}
	set selected(e) {
		this.asked = e, this.wire();
	}
	connectedCallback() {
		super.connectedCallback(), this.observer.observe(this, {
			childList: !0,
			subtree: !0,
			attributeFilter: [
				"name",
				"disabled",
				"slot"
			]
		}), this.wire();
	}
	disconnectedCallback() {
		super.disconnectedCallback(), this.observer.disconnect(), this.resizes.disconnect();
	}
	firstUpdated() {
		this.wire();
	}
	render() {
		return h`<div part="bar">
        <div part="tablist" role="tablist" aria-label=${this.label} @wheel=${this.wheel} @scroll=${this.fade}>
          <slot name="tab"></slot><span part="ink" aria-hidden="true"></span>
        </div>
        <slot name="end"></slot>
      </div>
      <slot></slot>`;
	}
	slotted(e, t) {
		let n = (n) => n instanceof e && n.slot === t;
		return [...this.children].filter(n);
	}
	wire() {
		let e = this.slotted(hC, "tab"), t = this.slotted(gC, ""), n = e.filter(xC).map((e) => e.name), r = [this.asked, this.shown].find((e) => n.includes(e)) ?? n[0] ?? "";
		if (e.length > 0 && (this.asked = r), r !== this.shown) {
			let e = this.shown;
			this.shown = r, this.requestUpdate("selected", e);
		}
		[...e, ...t].forEach(vC);
		let i = bC(e), a = bC(t);
		for (let t of e) {
			CC(t);
			let e = i.get(t.name) === t ? a.get(t.name) : void 0;
			ew(t, t === i.get(r), e);
		}
		for (let e of t) {
			let t = a.get(e.name) === e ? i.get(e.name) : void 0;
			nw(e, e === a.get(r), t);
		}
		this.inkTab = i.get(r), this.track(e);
	}
	track(e) {
		this.resizes.disconnect();
		let t = this.shadowRoot?.querySelector("[part=\"tablist\"]");
		if (t) {
			for (let n of [t, ...e]) this.resizes.observe(n);
			this.placeInk();
		}
	}
	placeInk() {
		let e = this.shadowRoot?.querySelector("[part=\"tablist\"]"), t = this.shadowRoot?.querySelector("[part=\"ink\"]");
		if (!e || !t || (this.fade(), t.hidden = this.inkTab === void 0, this.inkTab === void 0)) return;
		let n = this.inkTab.getBoundingClientRect(), r = e.getBoundingClientRect().left - e.scrollLeft;
		this.inkWasUnder !== void 0 && this.inkWasUnder !== this.inkTab && t.classList.add("slides"), t.style.setProperty("--ox-tabs-ink-x", `${n.left - r}px`), t.style.setProperty("--ox-tabs-ink-w", `${n.width}px`), this.inkWasUnder = this.inkTab;
	}
	fade = () => {
		let e = this.shadowRoot?.querySelector("[part=\"tablist\"]");
		e && (e.classList.toggle("more-left", e.scrollLeft > 0), e.classList.toggle("more-right", e.scrollLeft + e.clientWidth < e.scrollWidth - 1));
	};
	choose(e) {
		let t = this.shown;
		if (e !== void 0 && (this.selected = e.name), this.shown === t) return;
		let n = {
			detail: { tab: this.shown },
			bubbles: !0,
			composed: !0
		};
		this.dispatchEvent(new CustomEvent("oxedi-tab-change", n));
	}
	tabOf(e) {
		let t = e.target;
		if (t instanceof Node) return this.slotted(hC, "tab").find((e) => e.contains(t));
	}
	onKeydown(e) {
		let t = TC.get(e.key), n = this.tabOf(e);
		if (t === void 0 || n === void 0) return;
		let r = this.slotted(hC, "tab").filter(xC), i = r[t(r.indexOf(n), r.length)];
		e.preventDefault(), this.choose(i), i?.focus();
	}
};
function ew(e, t, n) {
	e.setAttribute("role", "tab"), e.setAttribute("aria-selected", String(t)), e.tabIndex = t ? 0 : -1, yC(e, "aria-disabled", e.disabled ? "true" : void 0), yC(e, "aria-controls", n?.id);
}
function tw(e) {
	let t = e.currentTarget;
	if (!(t instanceof HTMLElement) || e.deltaX !== 0) return;
	let n = t.scrollLeft;
	t.scrollLeft += e.deltaMode === WheelEvent.DOM_DELTA_PIXEL ? e.deltaY : e.deltaY * wC, t.scrollLeft !== n && e.preventDefault();
}
function nw(e, t, n) {
	e.setAttribute("role", "tabpanel"), e.tabIndex = 0, e.hidden = !t, yC(e, "aria-labelledby", n?.id);
}
customElements.get("ox-tab") || customElements.define("ox-tab", hC), customElements.get("ox-tab-panel") || customElements.define("ox-tab-panel", gC), customElements.get("ox-tabs") || customElements.define("ox-tabs", EC);
// src/oxedi-viewer/components/side-panel/side-panel.ts
var rw = a("[part=side-panel]{box-sizing:border-box;min-width:0;padding:0 var(--ox-space-4) var(--ox-space-3) var(--ox-space-6)}[part=side-panel] dl{gap:var(--ox-space-1) var(--ox-space-3);font-size:var(--ox-text-sm);grid-template-columns:auto minmax(0,1fr);margin:0;display:grid}[part=side-panel] dt{color:var(--ox-text-muted)}[part=side-panel] dd{font-family:var(--ox-font-mono);text-align:right;overflow-wrap:anywhere;margin:0}[part=side-panel] dd.unavailable{color:var(--ox-text-muted);font-family:var(--ox-font-sans);text-align:left}");
function iw(e) {
	return h`<div part="side-panel" role="group" aria-label="File facts">
    <dl>${e.map(({ label: e, shown: t }) => h`<dt>${e}</dt>${function(e) {
		switch (e.kind) {
			case "read": return h`<dd>${e.text}</dd>`;
			case "unavailable": return h`<dd class="unavailable">unavailable: ${e.reason}</dd>`;
		}
	}(t)}`)}</dl>
  </div>`;
}
// src/oxedi-viewer/components/status-bar/status-bar.ts
var aw = a("[part=status-bar]{min-width:0;height:26px;padding:0 var(--ox-space-1-5);border-top:1px solid var(--ox-line);background:var(--ox-surface-sunk);color:var(--ox-text-muted);font-family:var(--ox-font-mono);font-size:var(--ox-text-sm);white-space:nowrap;align-items:center;display:flex;overflow:hidden}[part=status-bar]>span{padding:0 var(--ox-space-2)}[part=status-bar]>span:last-child{margin-left:auto}"), ow = (e, t) => Math.min(Math.max(Math.trunc(e), 0), Math.max(t - 1, 0));
function sw(e, t) {
	let n = new Int32Array(t + 1);
	for (let { first: r, last: i } of e) {
		let [e, a] = [ow(r, t), ow(i, t) + 1];
		n[e] = (n[e] ?? 0) + 1, n[a] = (n[a] ?? 0) - 1;
	}
	let r = new Int32Array(t + 1), i = 0;
	for (let e = 0; e < t; e += 1) i += n[e] ?? 0, r[e + 1] = (r[e] ?? 0) + +(i > 0);
	return r;
}
function cw(e, t, n, r) {
	let i = Int32Array.from(t.flatMap(({ spans: e }) => e.map(({ first: e }) => e))).sort();
	return {
		total: e,
		rows: t.map((t) => ({
			row: t,
			covered: sw(t.spans, e)
		})),
		marks: [...n].sort((e, t) => e.segment - t.segment),
		ticks: [...r].sort((e, t) => e.segment - t.segment),
		starts: i
	};
}
var lw = (e) => ({
	first: 0,
	count: Math.max(e, 1)
});
function uw({ first: e, count: t }, n, r) {
	let i = Math.min(Math.max(Math.round(t), Math.min(r, n), 1), Math.max(n, 1));
	return {
		first: Math.min(Math.max(Math.round(e), 0), Math.max(n - i, 0)),
		count: i
	};
}
function dw(e, t, n, r, i) {
	let a = e.count * t;
	return uw({
		first: n - (e.count === 0 ? 0 : (n - e.first) / e.count) * a,
		count: a
	}, r, i);
}
var fw = (e, t, n, r) => uw({
	first: e.first + t,
	count: e.count
}, n, r), pw = (e, { first: t, count: n }, r) => t + Math.floor(Math.min(Math.max(e, 0), r - 1) * n / r), mw = (e, { first: t, count: n }, r) => (e - t) * r / n;
function hw({ covered: e }, { first: t, count: n }, r) {
	let i = r.length;
	for (let a = 0; a < i; a += 1) {
		let o = t + Math.floor(a * n / i), s = Math.max(t + Math.floor((a + 1) * n / i), o + 1);
		r[a] = ((e[s] ?? 0) - (e[o] ?? 0)) / (s - o);
	}
}
function gw(e, t, n) {
	let [r, i] = [0, e.length];
	for (; r < i;) {
		let a = r + i >> 1, o = e[a];
		o !== void 0 && n(o) < t ? r = a + 1 : i = a;
	}
	return r;
}
function _w({ row: e }, { first: t, count: n }) {
	return {
		from: gw(e.spans, t, (e) => e.last),
		to: gw(e.spans, t + n, (e) => e.first)
	};
}
function vw(e, t, n, r = 5) {
	let { from: i, to: a } = _w(e, t);
	return a - i <= n / r ? "bands" : "density";
}
function yw(e, t, n, r) {
	let i = [], a = t.first + t.count;
	for (let o = gw(e, t.first, (e) => e.segment); o < e.length; o += 1) {
		let s = e[o];
		if (s === void 0 || s.segment >= a) break;
		let c = mw(s.segment, t, n), l = i.at(-1);
		l !== void 0 && c - l.x < r ? (l.marks.push(s), l.last = s.segment) : i.push({
			x: c,
			first: s.segment,
			last: s.segment,
			marks: [s]
		});
	}
	return i;
}
function bw(e, t, n) {
	let [r, i] = [0, e.length];
	for (; r < i;) {
		let n = r + i >> 1;
		(e[n] ?? 0) <= t ? r = n + 1 : i = n;
	}
	return e[n === 1 ? r : r - 1 - (e[r - 1] === t)] ?? t;
}
// src/components/ox-overview-bar/draw.ts
var $ = {
	axis: 13,
	pins: 16,
	rows: 78,
	ticks: 15
}, xw = $.axis + $.pins + $.rows + $.ticks, Sw = $.axis + $.pins;
function Cw(e, t, n, r) {
	e.fillStyle = r.faint, e.font = "10px ui-monospace, monospace", e.textBaseline = "middle";
	let i = function(e, t) {
		let n = e * 90 / Math.max(t, 1), r = 10 ** Math.floor(Math.log10(Math.max(n, 1)));
		return [
			1,
			2,
			5,
			10
		].map((e) => e * r).find((e) => e >= n) ?? r * 10;
	}(t.count, n);
	for (let r = Math.ceil(t.first / i) * i; r < t.first + t.count; r += i) e.fillText(String(r + 1), mw(r, t, n) + 2, $.axis / 2);
}
function ww(e, t, n, r, i, a, o) {
	let s = o.levels[t.row.level], { from: c, to: l } = _w(t, n);
	e.font = "10px ui-monospace, monospace";
	for (let u = c; u < l; u += 1) {
		let c = t.row.spans[u];
		if (c === void 0) continue;
		let [l, d] = [Math.max(mw(c.first, n, r), 0), Math.min(mw(c.last + 1, n, r), r)];
		e.fillStyle = o.bands[t.row.level], e.fillRect(l, i + 1, Math.max(d - l, 1), a - 2), e.fillStyle = s, e.fillRect(l, i + 1, 2, a - 2), d - l > e.measureText(c.label).width + 8 && (e.fillStyle = o.text, e.fillText(c.label, l + 5, i + a / 2));
	}
}
function Tw(e, t, n, r, i) {
	let a = {
		first: 0,
		count: Math.max(t, 1)
	};
	e.fillStyle = i.line, e.fillRect(0, $.axis / 2, r, 1), e.strokeStyle = i.accent, e.lineWidth = 1.5;
	let o = mw(n.first, a, r);
	e.strokeRect(o + .75, 1.75, Math.max(mw(n.first + n.count, a, r) - o, 3) - 1.5, $.axis - 3.5);
}
function Ew(e, t, n, r, i) {
	let a = $.axis + $.pins / 2;
	return e.font = "10px ui-monospace, monospace", yw(t.marks, n, r, 14).map((t) => (e.fillStyle = i.neutral, e.beginPath(), e.arc(t.x, a, 4, 0, 2 * Math.PI), e.fill(), t.marks.length > 1 && (e.fillStyle = i.muted, e.fillText(String(t.marks.length), t.x + 6, a)), t.marks.length));
}
function eT(e, t, n, r, i) {
	let a = xw - $.ticks, o = 0;
	for (let s of t.ticks) {
		if (s.segment < n.first || s.segment >= n.first + n.count) continue;
		let t = mw(s.segment, n, r), c = s.kind === "major";
		e.fillStyle = c ? i.muted : i.strong, e.fillRect(t, c ? a : a + 4, c ? 2 : 1, c ? $.ticks : $.ticks - 8);
		let l = e.measureText(s.label).width + 8;
		t >= o && t + l < r && (e.fillText(s.label, t + 4, a + $.ticks / 2), o = t + l);
	}
}
function tT(e, t, n, r, i, a) {
	let o = i.length;
	e.fillStyle = a.surface, e.fillRect(0, 0, o, xw), n.count < t.total ? Tw(e, t.total, n, o, a) : Cw(e, n, o, a);
	let s = $.rows / Math.max(t.rows.length, 1);
	e.textBaseline = "middle";
	let c = t.rows.map((t, r) => {
		let c = vw(t, n, o);
		return c === "bands" ? ww(e, t, n, o, Sw + r * s, s, a) : function(e, t, n, r, i, a, o) {
			hw(t, n, r), e.fillStyle = o.levels[t.row.level], r.forEach((t, n) => {
				t <= 0 || (e.globalAlpha = .2 + .8 * t, e.fillRect(n, i + 1, 1, a - 2));
			}), e.globalAlpha = 1;
		}(e, t, n, i, Sw + r * s, s, a), c;
	});
	e.fillStyle = a.line, e.fillRect(0, Sw + $.rows, o, 1), eT(e, t, n, o, a);
	let l = Ew(e, t, n, o, a);
	return r.kind === "segment" && r.segment >= n.first && r.segment < n.first + n.count && (e.fillStyle = a.accent, e.fillRect(Math.round(mw(r.segment + .5, n, o)) - 1, 0, 2, xw)), {
		window: n,
		modes: c,
		pins: l
	};
}
// src/components/ox-overview-bar/keys.ts
var nT = { kind: "none" }, rT = 2;
function iT({ ticks: e }, t, n) {
	return (n === 1 ? e.find((e) => e.segment > t) : [...e].reverse().find((e) => e.segment < t))?.segment ?? t;
}
function aT(e, t, n, r, i, a) {
	let { total: o } = i;
	if (o === 0) return nT;
	let s = n.kind === "segment" ? n.segment : r.first, c = (e) => ({
		kind: "pick",
		segment: Math.min(Math.max(e, 0), o - 1)
	});
	switch (e) {
		case "ArrowRight":
		case "ArrowUp": return c(t ? bw(i.starts, s, 1) : s + 1);
		case "ArrowLeft":
		case "ArrowDown": return c(t ? bw(i.starts, s, -1) : s - 1);
		case "PageDown": return c(iT(i, s, 1));
		case "PageUp": return c(iT(i, s, -1));
		case "Home": return c(0);
		case "End": return c(o - 1);
		case "+":
		case "=": return {
			kind: "window",
			window: dw(r, 1 / rT, s, o, a)
		};
		case "-": return {
			kind: "window",
			window: dw(r, rT, s, o, a)
		};
		case "0": return {
			kind: "window",
			window: lw(o)
		};
		default: return nT;
	}
}
// src/components/ox-overview-bar/tip.ts
function oT(e, t, n, r) {
	let i = t.first + Math.floor(r * t.count / n), a = Math.max(t.first + Math.floor((r + 1) * t.count / n), i + 1) - 1, o = {
		first: i,
		count: a - i + 1
	};
	return {
		first: i,
		last: a,
		rows: e.rows.flatMap((e) => {
			let { from: t, to: n } = _w(e, o), [r, i] = [e.row.spans[t], e.row.spans[n - 1]];
			if (r === void 0 || i === void 0) return [];
			let a = n - t === 1 ? r.label : `${n - t} spans, ${r.label} to ${i.label}`;
			return [{
				level: e.row.level,
				label: e.row.label,
				text: a
			}];
		}),
		marks: yw(e.marks, t, n, 14).find((e) => Math.abs(e.x - r) <= 7)?.marks.map((e) => e.label) ?? []
	};
}
// src/components/ox-overview-bar/ox-overview-bar.ts
var sT = 14, cT = (e, t = "") => ({
	interchange: e(`--ox-lv-interchange${t}`),
	group: e(`--ox-lv-group${t}`),
	transaction: e(`--ox-lv-transaction${t}`),
	"loop-1": e(`--ox-lv-1${t}`),
	"loop-2": e(`--ox-lv-2${t}`),
	"loop-3": e(`--ox-lv-3${t}`),
	deeper: e(`--ox-lv-deep${t}`)
}), lT = (e) => ({
	surface: e("--ox-surface-1"),
	text: e("--ox-text"),
	faint: e("--ox-text-faint"),
	line: e("--ox-line"),
	accent: e("--ox-accent"),
	muted: e("--ox-text-muted"),
	strong: e("--ox-line-strong"),
	neutral: e("--ox-neutral"),
	levels: cT(e),
	bands: cT(e, "-band")
}), { levels: uT, bands: dT, ...fT } = lT((e) => e), pT = [
	fT,
	uT,
	dT
].flatMap((e) => Object.values(e)), mT = { kind: "none" }, hT = 2, gT = rt`<path d="M2.5 6h7" />`, _T = rt`<path d="M2.5 6h7M6 2.5v7" />`, vT = rt`<path d="M1.5 4V1.5H4M8 1.5h2.5V4M10.5 8v2.5H8M4 10.5H1.5V8" />`, yT = (e) => h`<svg slot="icon" width="12" height="12" viewBox="0 0 12 12" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round">${e}</svg>`, bT = class extends _ {
	static properties = {
		total: { type: Number },
		rows: { attribute: !1 },
		marks: { attribute: !1 },
		ticks: { attribute: !1 },
		window: { attribute: !1 },
		cursor: { attribute: !1 },
		bracket: { attribute: !1 },
		describe: { attribute: !1 },
		width: { state: !0 },
		hover: { state: !0 }
	};
	static styles = a(":host{border-bottom:1px solid var(--ox-line);background:var(--ox-surface-1);height:124px;font-family:var(--ox-font-sans);font-size:var(--ox-text-sm);grid-template-columns:172px minmax(0,1fr);display:grid}[part=legend]{min-width:0;padding:var(--ox-space-1) var(--ox-space-2) 0 var(--ox-space-3);border-right:1px solid var(--ox-line);background:var(--ox-surface);flex-direction:column;display:flex}.tools{align-items:center;gap:1px;display:flex}.zoom{color:var(--ox-text-muted);font-family:var(--ox-font-mono);font-size:var(--ox-text-xs);margin-left:auto}[part=legend] ul{flex:1;align-content:center;margin:0;padding:0;list-style:none;display:grid}[part=legend] li{align-items:center;gap:var(--ox-space-2);min-width:0;color:var(--ox-text-muted);white-space:nowrap;text-overflow:ellipsis;display:flex;overflow:hidden}[part=strip]{min-width:0;padding:0 var(--ox-space-3) 0 var(--ox-space-2);cursor:crosshair;touch-action:none;outline:none;position:relative}[part=strip]:focus-visible{box-shadow:inset 0 0 0 2px var(--ox-focus-ring)}canvas{width:100%;height:124px;display:block}.watch{visibility:hidden;width:0;height:0;position:absolute;overflow:hidden}.watch i{transition:color 1ms step-start}[part=tip]{top:var(--ox-space-6);z-index:1;width:208px;padding:var(--ox-space-2);border:1px solid var(--ox-line);border-radius:var(--ox-radius-md);background:var(--ox-surface-1);color:var(--ox-text);font-size:var(--ox-text-xs);pointer-events:none;position:absolute}[part=tip] .range{margin-bottom:var(--ox-space-1);font-family:var(--ox-font-mono);font-weight:var(--ox-weight-strong)}[part=tip] ul{gap:2px;margin:0;padding:0;list-style:none;display:grid}[part=tip] li{align-items:center;gap:var(--ox-space-1);color:var(--ox-text-muted);display:flex}[part=tip] b{color:var(--ox-text);font-family:var(--ox-font-mono)}[part=tip] .marks{margin-top:var(--ox-space-1)}");
	#e = !1;
	#t = cw(0, [], [], []);
	#n = /* @__PURE__ */ new Float32Array();
	#r = {
		window: lw(0),
		modes: [],
		pins: []
	};
	#i = new ResizeObserver(([e]) => {
		this.width = Math.floor(e?.contentRect.width ?? 0);
	});
	#a = () => this.requestUpdate();
	constructor() {
		super(), this.total = 0, this.rows = [], this.marks = [], this.ticks = [], this.window = lw(0), this.cursor = mT, this.bracket = { kind: "none" }, this.describe = (e) => `Segment ${e + 1} of ${this.total}`, this.width = 0, this.hover = { kind: "none" };
	}
	get drawn() {
		return this.#r;
	}
	get least() {
		return Math.max(Math.ceil(this.width / 14), 1);
	}
	disconnectedCallback() {
		super.disconnectedCallback(), this.#i.disconnect();
	}
	firstUpdated() {
		let e = this.shadowRoot?.querySelector("[part=\"strip\"]");
		e instanceof HTMLElement && this.#i.observe(e);
	}
	willUpdate(e) {
		Number.isSafeInteger(this.total) && this.total >= 0 || (this.total = 0), (e.has("total") || e.has("rows") || e.has("marks") || e.has("ticks")) && (this.#t = cw(this.total, this.rows, this.marks, this.ticks)), e.has("width") && this.#n.length !== this.width && (this.#n = new Float32Array(this.width)), this.window = uw(this.window, this.total, this.least);
	}
	render() {
		let { cursor: e, total: t } = this, n = e.kind === "segment" ? e.segment : this.window.first;
		return h`<div part="legend">
        <div class="tools">
          <ox-button variant="quiet" size="xs" label="Zoom out" @click=${() => this.#l(hT)}>${yT(gT)}</ox-button>
          <ox-button variant="quiet" size="xs" label="Zoom in" @click=${() => this.#l(1 / hT)}>${yT(_T)}</ox-button>
          <ox-button variant="quiet" size="xs" label="Show the whole file" @click=${() => this.#s(lw(t))}>${yT(vT)}</ox-button>
          <span class="zoom">${Math.max(Math.round(t / Math.max(this.window.count, 1)), 1)}×</span>
        </div>
        <ul aria-hidden="true">
          ${this.rows.map((e) => h`<li><ox-level-mark level=${e.level}></ox-level-mark><span>${e.label}</span></li>`)}
        </ul>
      </div>
      <div
        part="strip"
        role="slider"
        tabindex="0"
        aria-label="File overview: the selected segment"
        aria-valuemin="1"
        aria-valuemax=${Math.max(t, 1)}
        aria-valuenow=${n + 1}
        aria-valuetext=${t === 0 ? "No segment" : this.describe(n)}
        @keydown=${this.#u}
        @pointerdown=${this.#p}
        @pointermove=${this.#m}
        @pointerup=${this.#h}
        @pointerleave=${() => this.hover = { kind: "none" }}
        @wheel=${this.#g}
      >
        <canvas aria-hidden="true"></canvas><span class="probe" hidden></span>${this.#o()}
        <span class="watch" aria-hidden="true" @transitionrun=${this.#a}>${pT.map((e) => h`<i style="color: var(${e})"></i>`)}</span>
      </div>`;
	}
	#o() {
		let { hover: e } = this;
		if (e.kind === "none") return h``;
		let { first: t, last: n, rows: r, marks: i } = e.tip;
		return h`<div part="tip" aria-hidden="true" style="left: ${Math.min(Math.max(e.x + 12, 0), Math.max(this.width - 220, 0))}px">
      <div class="range">Segments ${t + 1}${n > t ? `–${n + 1}` : ""}</div>
      <ul>${r.map(({ level: e, label: t, text: n }) => h`<li><ox-level-mark level=${e}></ox-level-mark><b>${t}</b> ${n}</li>`)}</ul>
      ${i.length === 0 ? "" : h`<ul class="marks">${i.map((e) => h`<li>${e}</li>`)}</ul>`}
    </div>`;
	}
	updated() {
		let e = this.shadowRoot?.querySelector("canvas"), t = e?.getContext("2d");
		if (e == null || t == null || this.width === 0) return;
		let n = globalThis.devicePixelRatio || 1;
		e.width = Math.round(this.width * n), e.height = Math.round(xw * n), t.setTransform(n, 0, 0, n, 0, 0), this.#r = tT(t, this.#t, this.window, this.cursor, this.#n, this.#_());
	}
	#s(e) {
		this.window = uw(e, this.total, this.least), this.dispatchEvent(new CustomEvent("oxedi-window-change", {
			detail: { window: this.window },
			bubbles: !0,
			composed: !0
		}));
	}
	#c(e) {
		this.dispatchEvent(new CustomEvent("oxedi-segment-pick", {
			detail: { segment: e },
			bubbles: !0,
			composed: !0
		}));
	}
	#l(e) {
		let t = this.cursor.kind === "segment" ? this.cursor.segment : this.window.first + this.window.count / 2;
		this.#s(dw(this.window, e, t, this.total, this.least));
	}
	#u = (e) => {
		let t = aT(e.key, e.shiftKey, this.cursor, this.window, this.#t, this.least);
		t.kind !== "none" && (e.preventDefault(), t.kind === "pick" ? this.#c(t.segment) : this.#s(t.window));
	};
	#d(e) {
		let t = (this.shadowRoot?.querySelector("canvas"))?.getBoundingClientRect(), n = e.clientX - (t?.left ?? 0);
		return {
			segment: pw(n, this.window, this.width),
			top: e.clientY - (t?.top ?? 0) < $.axis,
			x: n
		};
	}
	#f(e) {
		let t = Math.floor(Math.min(Math.max(e, 0), this.width) * this.total / Math.max(this.width, 1));
		this.#s({
			first: t - this.window.count / 2,
			count: this.window.count
		});
	}
	#p = (e) => {
		let { segment: t, top: n, x: r } = this.#d(e);
		n && this.window.count < this.total ? (this.#e = !0, e.currentTarget instanceof Element && e.currentTarget.setPointerCapture(e.pointerId), this.#f(r)) : this.#c(t);
	};
	#m = (e) => {
		let { x: t } = this.#d(e);
		this.#e ? this.#f(t) : this.width > 0 && (this.hover = {
			kind: "tip",
			x: t,
			tip: oT(this.#t, this.window, this.width, Math.min(Math.max(Math.floor(t), 0), this.width - 1))
		});
	};
	#h = () => {
		this.#e = !1;
	};
	#g = (e) => {
		e.preventDefault(), e.shiftKey || Math.abs(e.deltaX) > Math.abs(e.deltaY) ? this.#s(fw(this.window, Math.sign(e.deltaX || e.deltaY) * this.window.count / 10, this.total, this.least)) : this.#s(dw(this.window, e.deltaY < 0 ? 1 / hT : hT, this.#d(e).segment, this.total, this.least));
	};
	#_() {
		let e = this.shadowRoot?.querySelector(".probe");
		return lT((t) => e == null ? "transparent" : (e.style.color = `var(${t})`, getComputedStyle(e).color));
	}
};
customElements.get("ox-overview-bar") || customElements.define("ox-overview-bar", bT);
// src/oxedi-viewer/overview/overview-data.ts
var xT = 6, ST = (e) => `${e.name}#${e.ordinal}`;
function CT(e, t) {
	let n = [], r = [];
	for (let t of e) (n[t.depth] ??= []).push(t), (r[Math.min(t.depth, xT)] ??= []).push(t);
	return {
		rows: r.flatMap((e, t) => {
			if (e === void 0 || e.length === 0) return [];
			let n = e8(t), r = e.filter((e) => e.depth === t).map((e) => ({
				first: e.first,
				last: e.last,
				label: ST(e)
			}));
			return [{
				level: n,
				label: function(e) {
					let t = [...new Set(e.map((e) => e.name))];
					return `${t.slice(0, 3).join(", ")}${t.length > 3 ? ", …" : ""} · ${e.length} loop${e.length === 1 ? "" : "s"}`;
				}(e),
				spans: r
			}];
		}),
		marks: t.flatMap(({ place: e, level: t, kind: n }) => e.kind === "file" ? [] : [{
			segment: e.segment,
			label: `SNIP ${t} · ${n}`
		}]),
		ticks: e.flatMap((e) => e.depth === 1 || e.depth === 2 ? [{
			segment: e.first,
			kind: e.depth === 1 ? "major" : "minor",
			label: ST(e)
		}] : []),
		byDepth: n.map((e) => e ?? [])
	};
}
function wT(e, t) {
	let [n, r] = [0, e.length];
	for (; n < r;) {
		let i = n + r >> 1;
		(e[i]?.first ?? 0) <= t ? n = i + 1 : r = i;
	}
	let i = e[n - 1];
	return i !== void 0 && i.last >= t ? {
		loop: i,
		index: n - 1
	} : void 0;
}
function TT({ byDepth: e }, t, n, r) {
	let i = e.map((e) => wT(e, t)), a = [...i].reverse().find((e) => e !== void 0), o = i[2];
	return [
		`Segment ${t + 1} of ${n}`,
		...r === "" ? [] : [r],
		...a === void 0 ? [] : [`loop ${ST(a.loop)}`],
		...o === void 0 ? [] : [`transaction ${o.index + 1} of ${e[2]?.length ?? 0}`]
	].join(", ");
}
// src/oxedi-viewer/overview/file-overview.ts
var ET = {
	rows: [],
	marks: [],
	ticks: [],
	byDepth: []
}, eE = (e) => e instanceof Error ? e.message : String(e), tE = class extends _ {
	static properties = {
		file: { attribute: !1 },
		selection: { attribute: !1 },
		bracket: { attribute: !1 },
		overview: { state: !0 },
		window: { state: !0 }
	};
	static styles = a(":host{display:block;position:relative}.note{top:50%;right:var(--ox-space-4);color:var(--ox-text-muted);font-size:var(--ox-text-sm);pointer-events:none;margin:0;position:absolute;left:190px;transform:translateY(-50%)}");
	#e = new vb(this);
	constructor() {
		super(), this.file = u6, this.selection = i6, this.bracket = nb, this.overview = { kind: "loading" }, this.window = {
			first: 0,
			count: 1
		};
	}
	willUpdate(e) {
		e.has("file") && this.#n(this.file), this.selection.kind !== "none" && this.#e.shown(this.selection.segment, this.selection.segment);
	}
	render() {
		let { file: e, overview: t } = this, n = d6(e) && e.facts.segments.kind === "read" ? e.facts.segments.value : 0, r = t.kind === "loaded" ? t.data : ET, i = this.selection.kind === "none" ? { kind: "none" } : {
			kind: "segment",
			segment: this.selection.segment
		};
		return h`<ox-overview-bar
        .total=${n}
        .rows=${r.rows}
        .marks=${r.marks}
        .ticks=${r.ticks}
        .window=${this.window}
        .cursor=${i}
        .bracket=${this.bracket}
        .describe=${(e) => TT(r, e, n, this.#t(e))}
        @oxedi-window-change=${(e) => this.window = e.detail.window}
        @oxedi-segment-pick=${(e) => this.dispatchEvent(l6({
			kind: "segment",
			segment: e.detail.segment
		}))}
      ></ox-overview-bar>
      ${t.kind === "unavailable" ? h`<p class="note">The engine does not give the loops of this file: ${t.reason}</p>` : ""}`;
	}
	#t(e) {
		let t = mb(this.#e.cache, e);
		return t.kind === "row" && t.row.id.kind === "named" ? t.row.id.id : "";
	}
	#n(e) {
		if (this.overview = { kind: "loading" }, this.window = {
			first: 0,
			count: d6(e) && e.facts.segments.kind === "read" ? Math.max(e.facts.segments.value, 1) : 1
		}, this.#e.fileChanged(e), !d6(e)) return;
		let t = (t) => {
			this.file === e && (this.overview = t);
		};
		Promise.all([e.repository.loops(), e.repository.diagnostics()]).then(([e, n]) => t(e.kind === "read" ? {
			kind: "loaded",
			data: CT(e.value, n.kind === "read" ? n.value : [])
		} : e), (e) => t({
			kind: "unavailable",
			reason: eE(e)
		}));
	}
};
customElements.get("oxedi-file-overview") || customElements.define("oxedi-file-overview", tE);
// src/components/ox-switch/ox-switch.ts
var nE = class extends _ {
	static properties = { checked: {
		type: Boolean,
		reflect: !0
	} };
	static shadowRootOptions = {
		..._.shadowRootOptions,
		delegatesFocus: !0
	};
	static styles = a(":host{max-width:100%;display:inline-block}:host([hidden]){display:none}button{align-items:center;gap:var(--ox-space-2);max-width:100%;height:var(--ox-control-h-md);padding:0 var(--ox-space-1);border-radius:var(--ox-radius-md);color:var(--ox-text);font-family:var(--ox-font-sans);font-size:var(--ox-text-control);white-space:nowrap;cursor:pointer;background:0 0;border:0;margin:0;display:inline-flex}button:focus-visible{outline:2px solid var(--ox-focus-ring);outline-offset:1px}[part=track]{box-sizing:border-box;border:1px solid var(--ox-line-strong);border-radius:var(--ox-radius-full);background:var(--ox-surface-1);flex:none;width:30px;height:18px;position:relative}[part=track]:after{content:\"\";background:var(--ox-line-strong);border-radius:50%;width:12px;height:12px;position:absolute;top:2px;left:2px}:host([checked]) [part=track]{border-color:var(--ox-accent);background:var(--ox-accent)}:host([checked]) [part=track]:after{background:var(--ox-on-accent);transform:translate(12px)}[part=label]{text-overflow:ellipsis;min-width:0;overflow:hidden}@media (prefers-reduced-motion:no-preference){[part=track],[part=track]:after{transition:transform var(--ox-motion-slide) var(--ox-motion-ease), background var(--ox-motion-slide) var(--ox-motion-ease)}}@media (forced-colors:active){[part=track]:after{background:canvastext}:host([checked]) [part=track]{background:highlight}}");
	unnamed = new St("<ox-switch> has no label: write the setting it turns on, as <ox-switch>Mask patient data</ox-switch>");
	constructor() {
		super(), this.checked = !1, this.addEventListener("click", this.flip);
	}
	updated() {
		this.unnamed.check((this.textContent ?? "").trim() === "");
	}
	render() {
		return h`<button part="switch" type="button" role="switch" aria-checked=${String(this.checked)}>
      <span part="track" aria-hidden="true"></span><span part="label"><slot @slotchange=${() => this.requestUpdate()}></slot></span>
    </button>`;
	}
	flip = () => {
		this.checked = !this.checked;
		let e = { checked: this.checked };
		this.dispatchEvent(new CustomEvent("oxedi-switch-change", {
			detail: e,
			bubbles: !0,
			composed: !0
		}));
	};
};
customElements.get("ox-switch") || customElements.define("ox-switch", nE);
// src/oxedi-viewer/mask-switch.ts
var rE = (e) => e.detail.checked ? "masked" : "shown", iE = a("[part=title-bar]{align-items:center;gap:var(--ox-space-3);min-width:0;height:46px;padding:0 var(--ox-space-3);border-bottom:1px solid var(--ox-line);background:var(--ox-surface-sunk);display:flex}[part=title-bar] .file{align-items:center;gap:var(--ox-space-1-5);min-width:0;height:var(--ox-control-h-md);box-sizing:border-box;padding:0 var(--ox-space-1-5) 0 var(--ox-space-2);border:1px solid var(--ox-line-strong);border-radius:var(--ox-radius-lg);background:var(--ox-surface-1);font-family:var(--ox-font-mono);font-size:var(--ox-text-sm);display:flex}[part=title-bar] .name{text-overflow:ellipsis;white-space:nowrap;min-width:0;overflow:hidden}[part=title-bar] .size{color:var(--ox-text-faint);flex:none}[part=title-bar] .spacer{flex:1}"), aE = rt`<path d="M3 3l6 6M9 3l-6 6" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" />`, oE = (e) => `${(e / 1024).toFixed(1)} KB`;
function sE({ name: e, size: t, mask: n, onMask: r, onClose: i }) {
	return h`<div part="title-bar">
    <div class="file" title=${e}>
      <span class="name">${e}</span><span class="size">${oE(t)}</span>
      <ox-button variant="quiet" size="xs" label="Close ${e}" @click=${i}
        ><svg slot="icon" width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">${aE}</svg></ox-button
      >
    </div>
    <span class="spacer"></span>
    <ox-switch ?checked=${n === "masked"} @oxedi-switch-change=${(e) => r(rE(e))}>Mask patient data</ox-switch>
  </div>`;
}
// src/oxedi-viewer/components/frame/frame.ts
var cE = [
	iE,
	rw,
	aw,
	a("[part=frame]{grid-template-rows:auto auto minmax(0,1fr) auto;height:100%;min-height:0;display:grid}[part=frame] ox-tabs{min-height:0}[part=frame] .view{grid-template-columns:minmax(0,1fr);height:100%;min-height:0;display:grid}[part=frame] .empty{padding:var(--ox-space-6);color:var(--ox-text-muted);place-self:center;margin:0}")
];
function lE(e, { file: t, selection: n, memory: r, arrival: i, onShown: a }) {
	let o = {
		file: t,
		selection: n,
		facts: iw(y6(t.facts)),
		memory: r,
		arrival: i.view === e.id ? i.arrival : tb
	};
	return h`<ox-tab-panel name=${e.id} @oxedi-shown-range=${(t) => a(e.id, t.detail.range)}>
    <div class="view">${e.render(o)}</div>
  </ox-tab-panel>`;
}
function uE(e) {
	let { file: t, tab: n, selection: r, mask: i, bracket: a, onTab: o, onSelect: s, onShow: c, onClose: l } = e, { facts: u } = t;
	return h`<div part="frame" @oxedi-select=${(e) => s(e.detail.selection)} @oxedi-close-file=${(e) => {
		e.stopPropagation(), l();
	}}
    @oxedi-show=${(e) => c(e.detail)}>
    ${sE(e)}
    <oxedi-file-overview .file=${t} .selection=${r} .bracket=${a}></oxedi-file-overview>
    <ox-tabs selected=${n} @oxedi-tab-change=${(e) => o(e.detail.tab)}>
      ${sC.map((e) => h`<ox-tab slot="tab" name=${e.id}>${e.label}${function(e) {
		switch (e.kind) {
			case "none": return g;
			case "count": return h`<ox-badge variant="filled" count=${e.count} unit=${e.unit}></ox-badge>`;
		}
	}(e.count(u))}</ox-tab>`)}
      ${sC.map((t) => lE(t, e))}
    </ox-tabs>
    ${function(e) {
		return h`<div part="status-bar">
    ${e.map(({ text: e, title: t }) => h`<span title=${t}>${e}</span>`)}
  </div>`;
	}(S6(u, i, r))}
  </div>`;
}
// src/oxedi-viewer/components/intake/intake.ts
var dE = a("[part=intake]{box-sizing:border-box;max-width:40rem;margin:var(--ox-space-6) auto;padding:var(--ox-space-6);border:1.5px dashed var(--ox-line-strong);border-radius:var(--ox-radius-lg);background:var(--ox-surface)}[part=intake] .prompt{color:var(--ox-text-muted);font-family:var(--ox-font-mono);margin:0}[part=intake] .prompt b{color:var(--ox-syn-seg)}[part=intake] h2{margin:var(--ox-space-2) 0 var(--ox-space-1-5);font-size:var(--ox-text-lg);font-weight:var(--ox-weight-strong)}[part=intake] p{margin:0 0 var(--ox-space-4);color:var(--ox-text-muted)}[part=intake] .actions{align-items:center;gap:var(--ox-space-2);flex-wrap:wrap;display:flex}"), fE = (e) => {
	(e.target instanceof Element ? e.target.closest("[part=\"intake\"]") : null)?.querySelector("input")?.click();
};
function pE({ mask: e, onMask: t, onFiles: n, onSample: r }) {
	return h`<div part="intake">
    <p class="prompt" aria-hidden="true"><b>ISA</b>*00*…*00501*<b>~</b></p>
    <h2>Drop an X12 file anywhere</h2>
    <p>An 835 or an 837P is read right here, in this page. It is never uploaded.</p>
    <div class="actions">
      <ox-button variant="primary" @click=${fE}>Choose a file</ox-button>
      <ox-button @click=${r}>Try the sample</ox-button>
      <ox-switch ?checked=${e === "masked"} @oxedi-switch-change=${(e) => t(rE(e))}>Mask patient data</ox-switch>
    </div>
    <input type="file" hidden @change=${(e) => {
		let t = e.target;
		t instanceof HTMLInputElement && (n([...t.files ?? []]), t.value = "");
	}} />
  </div>`;
}
var mE = (e, t) => h`<ox-alert><span slot="title">${e}</span> ${t}</ox-alert>`, hE = (e) => h`<p part="status" role="status">${e}</p>`, gE = a("[part=question]{align-items:center;gap:var(--ox-space-2);flex-wrap:wrap;display:flex}[part=question]>p{flex-basis:100%;margin:0}"), _E = (e) => `${(e / 1048576).toFixed(1)} MB`, vE = ({ name: e, size: t, onConfirm: n, onCancel: r }) => h`<div part="question" role="group" aria-label="Large file">
    <p>${e} is ${_E(t)}. Reading a file this large can take a while and use a lot of memory.</p>
    <ox-button variant="primary" @click=${n}>Read it</ox-button>
    <ox-button @click=${r}>Cancel</ox-button>
  </div>`, yE = "ISA*00*          *00*          *ZZ*ACMEPAYER      *ZZ*SUNRISECLINIC  *240110*0900*^*00501*000000101*0*T*:~\nGS*HP*ACMEPAYER*SUNRISECLINIC*20240110*0900*101*X*005010X221A1~\nST*835*0001*005010X221A1~\nBPR*I*690*C*CHK************20240112~\nTRN*1*CHK100234*1512345678~\nREF*EV*RECV0001~\nDTM*405*20240110~\nN1*PR*ACME HEALTH PLAN~\nN3*100 MAIN ST~\nN4*SPRINGFIELD*IL*62701~\nPER*CX*CLAIMS DEPT*TE*8005551234~\nPER*BL*EDI SUPPORT*TE*8005559876*EM*edi@example.com~\nN1*PE*SUNRISE CLINIC*XX*1234567893~\nN3*200 OAK AVE~\nN4*SPRINGFIELD*IL*62702~\nREF*TJ*371234567~\nLX*1~\nCLP*CLM1001*1*300*200*60*12*PCN1001*11*1~\nNM1*QC*1*DOE*JANE****MI*MBR0001~\nNM1*82*1*SMITH*JOHN****XX*1234567893~\nREF*1L*GRP77~\nDTM*232*20240105~\nDTM*233*20240105~\nAMT*AU*250~\nSVC*HC:99213*200*150**1~\nDTM*472*20240105~\nCAS*PR*1*30~\nCAS*CO*45*20~\nREF*6R*LINE0001~\nAMT*B6*180~\nSVC*HC:85025*100*50**1~\nDTM*472*20240105~\nCAS*PR*2*20**3*10~\nCAS*CO*45*20~\nREF*6R*LINE0002~\nAMT*B6*80~\nCLP*CLM1002*2*700*400*0*12*PCN1002*11*1~\nCAS*OA*23*50~\nNM1*QC*1*ROE*RICHARD****MI*MBR0002~\nDTM*232*20240106~\nDTM*233*20240108~\nSVC*HC:97110*700*450**4**5~\nDTM*472*20240106~\nCAS*CO*45*100*1*253*10**94*20**97*30**59*40**16*10~\nCAS*CO*96*40~\nREF*6R*LINE0003~\nLX*2~\nCLP*CLM2001*1*150*120*30*12*PCN2001*11*1~\nCAS*PR*2*30~\nNM1*QC*1*POE*ANNA****MI*MBR0003~\nNM1*82*2*SUNRISE CLINIC*****XX*1234567893~\nDTM*232*20240107~\nSVC*HC:99212*150*150**1~\nDTM*472*20240107~\nCLP*CLM2002*4*80*0*0*12*PCN2002*11*1~\nCAS*CO*29*80~\nNM1*QC*1*LOE*MARK****MI*MBR0004~\nDTM*232*20240102~\nPLB*1234567893*20241231*WO:OVERPAY01*25*L6:INTEREST01*-5*FB:BALANCE01*10~\nSE*58*0001~\nGE*1*101~\nIEA*1*000000101~\n", bE = "balanced_5010_sample.txt", xE = () => new Blob([yE]);
// src/oxedi-viewer/state-controller.ts
function SE(e) {
	let t = [];
	e.subscribe((e) => t.push(e))();
	for (let e of t) return e;
	throw Error("the source did not call a new listener with its state; subscribe must call it at once");
}
var CE = class {
	#e;
	#t;
	#n;
	#r = () => void 0;
	constructor(e, t) {
		this.#e = e, this.#t = t, this.#n = SE(t), e.addController(this);
	}
	get state() {
		return this.#n;
	}
	hostConnected() {
		this.#r = this.#t.subscribe((e) => {
			this.#n = e, this.#e.requestUpdate();
		});
	}
	hostDisconnected() {
		this.#r();
	}
}, wE = "the element has no engine-base attribute · add one naming the same-origin folder that serves the engine, such as engine-base=\"/engine/\"", TE = (e) => e.kind === "absent" ? wE : e.message;
function EE(e, t) {
	switch (e.kind) {
		case "empty": return { kind: "empty" };
		case "too-large": return {
			kind: "too-large",
			name: e.name,
			size: e.size
		};
		case "loading": return {
			kind: t ? "loading" : "starting",
			name: e.name,
			size: e.size
		};
		case "loaded": return {
			kind: "loaded",
			name: e.name,
			size: e.size,
			mask: e.mask,
			file: e.file
		};
		case "failed": return {
			kind: "failed",
			where: "file",
			message: e.message
		};
	}
}
function eD(e, t, n) {
	return e.kind === "urls" ? t.kind === "failed" ? {
		kind: "failed",
		where: "engine",
		message: t.message
	} : EE(n, t.kind === "ready") : {
		kind: "misconfigured",
		message: TE(e)
	};
}
var tD = (e) => e.kind === "misconfigured" ? [{
	where: "engine-base",
	message: e.message
}] : e.kind === "failed" ? [{
	where: e.where,
	message: e.message
}] : [], nD = ({ where: e, message: t }) => `${e}
${t}`;
function rD(e, t) {
	let n = new Set(tD(e).map(nD)), r = tD(t).filter((e) => !n.has(nD(e)));
	return [...t.kind === "loaded" && e.kind !== "loaded" ? [{
		type: "oxedi-loaded",
		detail: {
			name: t.name,
			size: t.size,
			facts: t.file.facts
		}
	}] : [], ...r.map((e) => ({
		type: "oxedi-error",
		detail: e
	}))];
}
// src/oxedi-viewer/oxedi-viewer.ts
var iD = ["masked", "shown"], aD = {
	engine: "The engine did not start",
	file: "The file was not read"
}, oD = (e) => e instanceof Error ? e : /* @__PURE__ */ Error(`the engine was not stopped: ${String(e)} · reload the page`), sD = class extends _ {
	static properties = { mask: { reflect: !0 } };
	static get observedAttributes() {
		return [...super.observedAttributes, "engine-base"];
	}
	static styles = [
		a(":root{color-scheme:light dark}:root,:host{--ox-surface:light-dark(#f6f5fb,#11131a);--ox-surface-1:light-dark(#fff,#171921);--ox-surface-2:light-dark(#eceefb,#22252f);--ox-surface-sunk:light-dark(#efeef6,#0c0d13);--ox-line:light-dark(#d6d8e4,#2f333f);--ox-line-strong:light-dark(#727785,#8c909f);--ox-text:light-dark(#131b2e,#e2e2ec);--ox-text-muted:light-dark(#424754,#c2c6d6);--ox-text-faint:light-dark(#5b606e,#959aa9);--ox-accent:light-dark(#0058be,#adc6ff);--ox-on-accent:light-dark(#fff,#002e6a);--ox-focus-ring:var(--ox-accent);--ox-mark:color-mix(in srgb, var(--ox-accent) 25%, transparent);--ox-ok:light-dark(#007a52,#4edea3);--ox-ok-bg:light-dark(#d1fae5,#0f2e25);--ox-info:light-dark(#075985,#4cd7f6);--ox-info-bg:light-dark(#e0f2fe,#0b2d36);--ox-warn:light-dark(#8a5000,#f5a524);--ox-warn-bg:light-dark(#fcebc6,#33260a);--ox-error:light-dark(#ba1a1a,#ffb4ab);--ox-error-bg:light-dark(#ffdad6,#4a1512);--ox-adjusted:var(--ox-accent);--ox-adjusted-bg:color-mix(in srgb, var(--ox-accent) 12%, transparent);--ox-neutral:var(--ox-text-muted);--ox-neutral-bg:var(--ox-surface-2);--ox-syn-seg:light-dark(#0058be,#adc6ff);--ox-syn-delim:light-dark(#5b606e,#9da1b0);--ox-syn-code:light-dark(#7b3a98,#dcb0f5);--ox-syn-num:light-dark(#00695f,#6fdccb);--ox-syn-date:light-dark(#a1324f,#f6a6bb);--ox-syn-text:light-dark(#131b2e,#e2e2ec);--ox-lv-interchange:light-dark(#454c5e,#b9bfce);--ox-lv-group:light-dark(#00696a,#4fd1c5);--ox-lv-transaction:light-dark(#0058be,#adc6ff);--ox-lv-1:light-dark(#6b3cc0,#c9aaff);--ox-lv-2:light-dark(#b0185e,#ff8cc0);--ox-lv-3:light-dark(#4a6e00,#b4d86a);--ox-lv-deep:light-dark(#8b4513,#f2a67a);--ox-lv-interchange-band:color-mix(in srgb, var(--ox-lv-interchange) 18%, transparent);--ox-lv-group-band:color-mix(in srgb, var(--ox-lv-group) 18%, transparent);--ox-lv-transaction-band:color-mix(in srgb, var(--ox-lv-transaction) 18%, transparent);--ox-lv-1-band:color-mix(in srgb, var(--ox-lv-1) 18%, transparent);--ox-lv-2-band:color-mix(in srgb, var(--ox-lv-2) 18%, transparent);--ox-lv-3-band:color-mix(in srgb, var(--ox-lv-3) 18%, transparent);--ox-lv-deep-band:color-mix(in srgb, var(--ox-lv-deep) 18%, transparent);--ox-font-sans:Inter, \"SF Pro Text\", \"Segoe UI Variable Text\", \"Segoe UI\", system-ui, \"Noto Sans\", Cantarell, sans-serif;--ox-font-mono:\"JetBrains Mono\", \"Berkeley Mono\", \"SF Mono\", \"Cascadia Code\", ui-monospace, Menlo, Consolas, \"DejaVu Sans Mono\", \"Liberation Mono\", monospace;--ox-text-xs:11px;--ox-text-sm:12px;--ox-text-md:13px;--ox-text-lg:14px;--ox-text-control:12.5px;--ox-text-pill:11.5px;--ox-weight-regular:400;--ox-weight-medium:500;--ox-weight-strong:600;--ox-radius-sm:2px;--ox-radius-md:4px;--ox-radius-lg:8px;--ox-radius-full:999px;--ox-space-1:4px;--ox-space-1-5:6px;--ox-space-2:8px;--ox-space-3:12px;--ox-space-4:16px;--ox-space-6:24px;--ox-control-h-md:30px;--ox-control-h-sm:26px;--ox-control-h-xs:24px;--ox-pill-h:20px;--ox-bar-h:40px;--ox-motion-slide:.22s;--ox-motion-ease:cubic-bezier(.2, .7, .2, 1);--ox-row-h:24px;--ox-row-h-dense:21px}[data-theme=light],:host([data-theme=light]){color-scheme:light}[data-theme=dark],:host([data-theme=dark]){color-scheme:dark}"),
		...cE,
		dE,
		gE,
		uC,
		a(":host{box-sizing:border-box;border:1px solid var(--ox-line);border-radius:var(--ox-radius-lg);background:var(--ox-surface-1);block-size:40rem;color:var(--ox-text);font-family:var(--ox-font-sans);font-size:var(--ox-text-md);line-height:1.45;display:block;position:relative;overflow:auto}:host([hidden]){display:none}[part=question],[part=status],ox-alert{margin:var(--ox-space-4)}")
	];
	makePorts = C3;
	#e = new w3(() => this.#g());
	#t = new x3(this.#e, this.#e, (e) => this.#w(e));
	#n = new CE(this, this.#e);
	#r = new CE(this, this.#t);
	#i = { kind: "empty" };
	#a = cC;
	#o = "hidden";
	#s = i6;
	#c = new _6();
	#l = {
		view: cC,
		arrival: tb
	};
	#u = 0;
	#d = /* @__PURE__ */ new Map();
	#f = Promise.resolve();
	constructor() {
		super(), this.mask = "masked", this.addEventListener("dragenter", (e) => this.#k(e));
	}
	async open(e, t = e instanceof File ? e.name : "file") {
		this.#h(), await this.#f, this.#v(), await this.#t.open(t, e);
	}
	confirm() {
		return this.#t.confirm();
	}
	cancel() {
		return this.#t.cancel();
	}
	close() {
		return this.#v(), this.#t.close();
	}
	disconnectedCallback() {
		super.disconnectedCallback(), queueMicrotask(() => {
			this.isConnected || this.#_();
		});
	}
	attributeChangedCallback(e, t, n) {
		super.attributeChangedCallback(e, t, n), e === "engine-base" && (this.#_(), this.requestUpdate());
	}
	willUpdate(e) {
		this.mask = xt(this.mask, iD, "masked"), e.has("mask") && this.#y();
	}
	updated() {
		let e = this.#m();
		for (let t of rD(this.#i, e)) this.#T(t);
		this.#i = e;
	}
	render() {
		return h`${this.#p()}${this.#o === "shown" ? dC({
			onLeave: () => this.#A("hidden"),
			onFiles: this.#O
		}) : g}`;
	}
	#p() {
		let e = this.#m();
		switch (e.kind) {
			case "misconfigured": return mE("The viewer cannot reach its engine", e.message);
			case "empty": return this.#E();
			case "starting": return hE(`Starting the engine to read ${e.name}…`);
			case "too-large": return vE({
				...e,
				onConfirm: () => void this.confirm(),
				onCancel: () => void this.cancel()
			});
			case "loading": return hE(`Reading ${e.name}…`);
			case "loaded": return uE({
				...e,
				tab: this.#a,
				selection: this.#s,
				memory: this.#c,
				arrival: this.#l,
				bracket: this.#d.get(this.#a) ?? nb,
				onMask: this.#D,
				onClose: () => void this.close(),
				onTab: (e) => this.#C(e),
				onSelect: (e) => this.#b({
					kind: "select",
					selection: e
				}),
				onShow: (e) => this.#x(e),
				onShown: (e, t) => this.#S(e, t)
			});
			case "failed": return h`${mE(aD[e.where], e.message)}${this.#E()}`;
		}
	}
	#m() {
		return eD(S3(this.getAttribute("engine-base"), location.href), this.#n.state, this.#r.state);
	}
	#h() {
		let e = S3(this.getAttribute("engine-base"), location.href);
		if (e.kind === "urls") return e.urls;
		throw Error(TE(e));
	}
	#g() {
		return this.makePorts(this.#h(), (e) => this.#w(e));
	}
	#_() {
		return this.#f = this.#f.then(async () => {
			this.#v(), await this.#t.close(), await this.#e.stop();
		}).catch((e) => this.#w(oD(e))), this.#f;
	}
	#v() {
		this.#c = new _6(), this.#l = {
			view: cC,
			arrival: tb
		}, this.#d = /* @__PURE__ */ new Map(), this.#b({ kind: "file-closed" });
	}
	#y() {
		this.#s = s6(this.#s, { kind: "mask-changed" }), this.mask === "masked" ? this.#t.mask() : this.#t.unmask();
	}
	#b(e) {
		this.#s = s6(this.#s, e), this.requestUpdate();
	}
	#x({ view: e, selection: t }) {
		lC(e, "") === e && (this.#a = e, this.#u += 1, this.#l = {
			view: e,
			arrival: {
				kind: "arrived",
				turn: this.#u
			}
		}, this.#b({
			kind: "select",
			selection: t
		}));
	}
	#S(e, t) {
		this.#d = new Map(this.#d).set(e, t), e === this.#a && this.requestUpdate();
	}
	#C(e) {
		this.#a = lC(e, this.#a), this.#b({ kind: "tab-changed" });
	}
	#w(e) {
		this.#T({
			type: "oxedi-error",
			detail: {
				where: "engine",
				message: e.message
			}
		});
	}
	#T({ type: e, detail: t }) {
		this.dispatchEvent(new CustomEvent(e, {
			detail: t,
			bubbles: !0,
			composed: !0
		}));
	}
	#E() {
		return pE({
			mask: this.mask,
			onMask: this.#D,
			onFiles: this.#O,
			onSample: () => void this.open(xE(), bE)
		});
	}
	#D = (e) => {
		this.mask = e;
	};
	#O = (e) => {
		this.#A("hidden");
		let [t] = e;
		t !== void 0 && this.open(t);
	};
	#k(e) {
		e.dataTransfer?.types.includes("Files") && this.#m().kind !== "misconfigured" && (e.preventDefault(), this.#A("shown"));
	}
	#A(e) {
		this.#o = e, this.requestUpdate();
	}
};
customElements.get("oxedi-viewer") || customElements.define("oxedi-viewer", sD);
export { sT as DEEPEST, Eb as LEVELS, Tb as OxAlert, pC as OxBadge, n6 as OxButton, r6 as OxChoiceGroup, d9 as OxDataGrid, i8 as OxLevelMark, bT as OxOverviewBar, s8 as OxPathBar, e7 as OxSegmentRuler, f9 as OxSqlEditor, xb as OxStatusPill, nE as OxSwitch, hC as OxTab, gC as OxTabPanel, EC as OxTabs, Ex as OxVirtualList, sD as OxediViewer, a8 as PATH_MODES, Cx as SEMANTICS, C3 as duckDbPorts, r8 as levelLabel, e8 as levelOf };
