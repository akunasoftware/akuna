// node_modules/svelte/src/internal/shared/utils.js
var e = Array.isArray, t = Array.prototype.indexOf, n = Array.prototype.includes, r = Array.from, i = Object.defineProperty, a = Object.getOwnPropertyDescriptor, o = Object.getOwnPropertyDescriptors, s = Object.prototype, c = Array.prototype, l = Object.getPrototypeOf, u = Object.isExtensible, d = () => {};
function f(e) {
	return typeof e?.then == "function";
}
function p() {
	var e, t;
	return {
		promise: new Promise((n, r) => {
			e = n, t = r;
		}),
		resolve: e,
		reject: t
	};
}
function m(e, t) {
	if (Array.isArray(e)) return e;
	if (t === void 0) return Array.from(e);
	if (!(Symbol.iterator in Object(e))) {
		let n = Math.min(t, e.length);
		return Array.from({ length: n }, (t, n) => e[n]);
	}
	let n = [];
	for (let r of e) if (n.push(r), n.length === t) break;
	return n;
}
var h = 1024, g = 2048, _ = 4096, v = 8192, ee = 16384, te = 32768, y = 1 << 25, ne = 65536, re = 1 << 19, ie = 1 << 25, ae = 1 << 21, oe = 1 << 22, se = 1 << 23, b = 1 << 26, ce = Symbol("$state"), le = Symbol("component"), ue = Symbol("legacy props"), de = Symbol("attributes"), fe = Symbol("class"), pe = Symbol("style"), me = Symbol("text"), he = Symbol("form reset"), ge = !!globalThis.document?.contentType && globalThis.document.contentType.includes("xml"), _e = {}, x = Symbol("uninitialized");
function et(e) {
	console.warn("https://svelte.dev/e/hydration_mismatch");
}
function tt() {
	console.warn("https://svelte.dev/e/svelte_boundary_reset_noop");
}
// node_modules/svelte/src/internal/client/dom/hydration.js
var S = !1;
function C(e) {
	S = e;
}
var w;
function nt(e) {
	if (e === null) throw et(), _e;
	return w = e;
}
function rt() {
	return nt(to(w));
}
function T(e) {
	if (S) {
		if (to(w) !== null) throw et(), _e;
		w = e;
	}
}
function it(e = 1) {
	if (S) {
		for (var t = e, n = w; t--;) n = to(n);
		w = n;
	}
}
function at(e = !0) {
	for (var t = 0, n = w;;) {
		if (lo(n) === 8) {
			var r = _o(n) ?? "";
			if (r === "]") {
				if (t === 0) return n;
				--t;
			} else (r === "[" || r === "[!" || r.startsWith("[?") || r[0] === "[" && !isNaN(Number(r.slice(1)))) && (t += 1);
		}
		var i = to(n);
		e && go(n), n = i;
	}
}
function ot(e) {
	if (!e || lo(e) !== 8) throw et(), _e;
	return _o(e) ?? "";
}
// node_modules/svelte/src/internal/client/reactivity/equality.js
function st(e) {
	return e === this.v;
}
function ct(e) {
	return !function(e, t) {
		return e == e ? e !== t || typeof e == "object" && !!e || typeof e == "function" : t == t;
	}(e, this.v);
}
function lt() {
	throw Error("https://svelte.dev/e/effect_update_depth_exceeded");
}
function ut() {
	throw Error("https://svelte.dev/e/invalid_bundler_config");
}
function dt() {
	throw Error("https://svelte.dev/e/svelte_boundary_reset_onerror");
}
// node_modules/svelte/src/internal/client/dom/task.js
var ft = [];
function pt() {
	var e = ft;
	ft = [], function(e) {
		for (var t = 0; t < e.length; t++) e[t]();
	}(e);
}
function mt(e) {
	if (ft.length === 0 && !lr) {
		var t = ft;
		queueMicrotask(() => {
			t === ft && pt();
		});
	}
	ft.push(e);
}
function ht() {
	for (; ft.length > 0;) pt();
}
// node_modules/svelte/src/internal/client/reactivity/status.js
var gt = ~(g | _ | h);
function _t(e, t) {
	e.f = e.f & gt | t;
}
function en(e) {
	e.f & 512 || e.edges === null ? _t(e, h) : _t(e, _);
}
// node_modules/svelte/src/internal/client/context.js
var tn = null;
function nn(e) {
	tn = e;
}
function rn(e, t = !1, n) {
	tn = {
		p: tn,
		i: !1,
		c: null,
		e: null,
		s: e,
		x: null,
		r: L,
		l: null
	};
}
function an(e) {
	var t = tn, n = t.e;
	if (n !== null) {
		t.e = null;
		for (var r of n) fs(r);
	}
	return e !== void 0 && (t.x = e), t.i = !0, tn = t.p, on(e);
}
function on(e = {}) {
	return i(e, le, { value: !0 }), e;
}
function sn() {
	return !0;
}
// node_modules/svelte/src/internal/client/custom-renderer/state.js
var cn = null;
function ln(e = !0) {
	al(null), il(null), nn(null), e && D?.deactivate();
}
function un(e) {
	for (; e.merged !== null;) e = e.merged;
	return e;
}
function dn(e) {
	var t = 2 | g;
	return L !== null && (L.f |= re), {
		ctx: tn,
		deps: null,
		dv: null,
		edges: null,
		effects: null,
		equals: st,
		f: t,
		fn: e,
		reactions: null,
		rv: 0,
		v: x,
		wv: 0,
		parent: L,
		ac: null
	};
}
function E(e) {
	let t = dn(e);
	return sl(t), t;
}
function fn(e) {
	let t = dn(e);
	return t.equals = ct, t;
}
function pn(e) {
	var t = e.effects;
	if (t !== null) {
		e.effects = null;
		for (var n = 0; n < t.length; n += 1) ic(t[n]);
	}
}
function mn(e) {
	var t = L, n = e.parent;
	if (!gc && n !== null && e.v !== x && n.f & 24576) return console.warn("https://svelte.dev/e/derived_inert"), en(e), e.v;
	al(n);
	try {
		return pn(e), pu(e);
	} finally {
		al(t);
	}
}
function hn(e) {
	var t = e;
	if (uu(t)) {
		var n = k?.records, r = n?.get(t), i = r === void 0 ? null : cu(t);
		if (r !== void 0 && au(r.deps, r.dv, i)) {
			if (lu(i)) return;
			n.delete(t), td(t, r);
		} else mn(t);
	}
}
function gn(e) {
	return e;
}
function _n(e) {
	if (e.effects !== null) for (let t of e.effects) t.teardown && t.fn !== null && sd(t);
}
// node_modules/svelte/src/internal/client/reactivity/batch.js
var er = null, tr = null, D = null, nr = null, rr = null;
function ir(e) {
	rr = e;
}
function ar(e) {
	var t = rr = {
		reverted_values: new Map(rr?.reverted_values),
		derived_cache: new Map(),
		parent: rr
	};
	for (let [n, r] of e ?? []) t.reverted_values.set(n, r);
	return t;
}
function or(e) {
	for (var t = rr; t !== null; t = t.parent) t.reverted_values.delete(e), t.derived_cache.clear();
}
var O = null, sr = null, k = null, cr = null, lr = !1, ur = null, dr = null, fr = 0, pr = null, mr = 0, hr = 1, gr = null, _r = 0, ei = [], ti = [], ni = class e {
	id = hr++;
	started = !1;
	linked = !0;
	prev = null;
	next = null;
	async_deriveds = new Map();
	current = new Map();
	previous = new Map();
	records = null;
	folded = [];
	#e = null;
	#t = null;
	#n = new Map();
	#r = [];
	#i = null;
	#a = new Map();
	#o = [];
	#s = new Set();
	#c = new Set();
	is_fork = !1;
	merged = null;
	merge_requests = new Set();
	constructor() {
		tr === null ? er = tr = this : (tr.next = this, this.prev = tr), tr = this;
	}
	#l() {
		return !1;
	}
	#u(e) {
		if (this.#s.has(e)) return !0;
		if (this.#c.has(e)) return !1;
		if (e.f & 33554432) return !0;
		for (var t = this.folded.length - 1; t >= 0; t--) {
			var n = this.folded[t];
			if (n.#s.has(e)) return !0;
			if (n.#c.has(e)) return !1;
		}
		return !1;
	}
	is_skipped(e) {
		for (var t = e; t !== null; t = t.parent) if (this.#u(t)) return !0;
		return !1;
	}
	is_blocked_by(e, t = null) {
		return !1;
	}
	is_boundary_ready(e) {
		return !0;
	}
	skip_effect(e) {
		this.#s.add(e), this.#c.delete(e);
	}
	unskip_effect(e) {
		(this.#s.delete(e) || !this.#c.has(e) && e.f & 33554432) && this.revalidate_branch(e), this.#c.add(e);
	}
	get has_skipped_branches() {
		return this.#s.size > 0;
	}
	unskip_new_effect(e) {
		this.#c.add(e);
	}
	revalidate_branch(e) {
		for (var t = e.first; t !== null; t = t.next) {
			var n = t.f;
			!(n & 24576) && !this.#u(t) && (!(n & 131168) && t.fn !== null && this.schedule(t, _), this.revalidate_branch(t));
		}
	}
	#d(e) {
		var t = [];
		for (let i of this.#o) if (!(i.f & 24576 || !(i.f & 6144))) {
			for (var n = i, r = !1; n.parent !== null;) if ((n = n.parent).f & 96) {
				if (n.wv === e) {
					r = !0;
					break;
				}
				n.wv = e;
			}
			r || t.push(n);
		}
		return this.#o = [], t;
	}
	#f() {
		for (var e = this; e !== null;) e = e.#p();
	}
	#p() {
		if (D = nr = this, this.#r.length > 0) {
			for (let e of this.#r) {
				var t = this.#n.get(e) ?? 0;
				t <= 1 ? this.#n.delete(e) : this.#n.set(e, t - 1);
			}
			this.#r.length = 0;
		}
		if (rr?.derived_cache.clear(), this.started = !0, gr = this.id, this.#a.size > 0) {
			for (let [e, t] of this.#a) this.#x(e, t);
			this.#a.clear();
		}
		this.activate();
		var n = ur = [], r = [], i = dr = [];
		for (_r + 1; this.#o.length > 0;) {
			fr++ > 1e3 && (this.#C(), ai());
			var a = ++_r, o = this.#d(a);
			ei.push(o), ti.push(a);
			try {
				for (let e = 0; e < o.length; e++) {
					var s = o[e];
					s.f & 16384 || this.#m(s, n, r, a);
				}
			} catch (e) {
				let t = this.#l();
				if (t) this.#y(r), this.#y(n), this.#y(this.#o), this.#y(i);
				else {
					for (let e of this.#o) _t(e, h);
					for (let e of i) _t(e, h);
				}
				this.#o = [];
				for (let e of o) hi(e, 0);
				throw t || this.discard(), e;
			} finally {
				ei.pop(), ti.pop();
			}
			if (this.#o.length > 0) {
				for (let e of r) this.#o.push(e);
				for (let e of n) this.#o.push(e);
				r.length = 0, n.length = 0;
			}
		}
		if (D = null, i.length > 0) {
			var c = e.ensure();
			for (let e of i) e.f & 1024 || c.schedule(e, _);
		}
		if (dr = ur = null, this.merge_requests.size > 0) {
			let e = Array.from(this.merge_requests, un).filter((e) => e !== this && e.linked && !e.is_fork).sort((e, t) => e.id - t.id);
			if (this.merge_requests.clear(), e.length > 0) {
				this.#y(r), this.#y(n);
				for (var l = this, u = e.length; u--;) {
					var d = e[u];
					d !== l && (d.#_(l), l = d);
				}
				return l;
			}
		}
		let f = this.#h();
		if (f) return this.#y(r), this.#y(n), f.#_(this), f;
		this.#S(!0), this.#b(this.#e);
		var p = oi, m = si;
		try {
			oi = !0, di(n, di(r));
		} finally {
			oi = p, si = m;
		}
		this.#i?.resolve();
		var g = D;
		if (this.#n.size === 0 && (this.#o.length === 0 || g !== null) && this.#C(), g !== null && rr !== null) for (let [e, t] of rr.reverted_values) g.previous.get(e)?.wv !== t.wv && rr.reverted_values.delete(e);
		return g;
	}
	#m(e, t, n, r) {
		e.wv = r - 1;
		for (var i = e.first; i !== null;) {
			var a = i.f, o = !!(a & 96);
			if (!(o && i.wv < r || a & 139264 || this.#u(i)) && i.fn !== null) {
				o ? a & 64 && (i.wv = r - 1) : a & 4 ? t.push(i) : a & 1048576 ? n.push(i) : uu(i) && sd(i);
				var s = i.first;
				if (s !== null) {
					i = s;
					continue;
				}
			}
			for (; i !== null;) {
				var c = i.next;
				if (c !== null) {
					i = c;
					break;
				}
				i = i.parent;
			}
		}
	}
	#h() {
		for (var e = this.prev; e !== null; e = e.prev) if (!e.is_fork && this.#g(e)) return e;
		return null;
	}
	#g(e) {
		for (let t of this.current.keys()) if (e.current.has(t)) return !0;
		return !1;
	}
	#_(e) {
		for (let t of e.merge_requests) this.merge_requests.add(t);
		e.merge_requests.clear();
		for (let [t, n] of e.current) {
			if (!this.previous.has(t)) {
				let n = e.previous.get(t);
				n && this.previous.set(t, n);
			}
			this.current.set(t, n);
		}
		for (let [t, n] of e.records ?? []) t.f & 16 || (this.records?.get(t), (this.records ??= new Map()).set(t, n), e.records?.delete(t));
		if (e.#r.length > 0) {
			for (let t of e.#r) this.#r.push(t);
			e.#r.length = 0;
		}
		if (e.#a.size > 0) {
			for (let [t, n] of e.#a) this.#v(t, n);
			e.#a.clear();
		}
		let t = () => e.discard();
		this.oncommit(t), this.ondiscard(t), e.merged = this, e.#C();
	}
	#v(e, t) {
		(t === 2048 || this.#a.get(e) !== 2048) && this.#a.set(e, t);
	}
	#y(e) {
		for (var t = 0; t < e.length; t += 1) {
			var n = e[t], r = n.f & (g | _);
			r !== 0 && (this.#v(n, n.dv === null ? _ : r), _t(n, h));
		}
	}
	capture(e, t, n, r = !1, i = null) {
		var a = this.previous.get(e), o = fi(this, e);
		a === void 0 && ((a = o?.previous.get(e)) !== void 0 || e.v === x && e.f & 4194306 || (a = {
			v: e.v,
			wv: e.wv,
			e: (e.f & se) !== 0,
			assigned: (e.f & b) !== 0
		}), a !== void 0 && this.previous.set(e, a)), gc ? or(e) : a !== void 0 && (rr?.reverted_values.set(e, a), rr?.derived_cache.clear());
		var s = {
			v: t,
			wv: n ? e.wv : ru(),
			e: r,
			assigned: !!(e.f & 2),
			async: (e.f & oe) !== 0
		};
		this.current.set(e, s), oi && (si ??= new Set()).add(e), O?.set(e, s), n && tu(), sr?.delete(e), !this.is_fork && o !== null && o.previous.set(e, s), !this.is_fork && !n && o === null && pi(e, s), n || (pr = null, mr = 0, this.mark(e, g, i), pr = null, ps && gi.size > 0 && _i === 0 && aa());
	}
	deactivate() {
		D = nr = O = sr = k = null;
	}
	flush() {
		var e = ar(this.previous);
		try {
			this.#f();
		} finally {
			fr = 0, dr = ur = cr = null, rr = e.parent, this.deactivate();
		}
	}
	discard() {
		this.#b(this.#t), this.#C(), this.#i?.resolve();
	}
	commit_writes() {}
	increment(e) {}
	decrement(e) {}
	oncommit(e) {
		(this.#e ??= new Map()).set(e, li?.size ? li : null);
	}
	ondiscard(e) {
		(this.#t ??= new Map()).set(e, li?.size ? li : null);
	}
	#b(e) {
		e !== null && e.size !== 0 && (fd(() => {
			for (let [n, r] of e) if (r === null) n(this);
			else {
				var t = ar();
				for (let [e, n] of r) t.reverted_values.has(e) && t.reverted_values.set(e, n);
				try {
					n(this);
				} finally {
					rr = t.parent;
				}
			}
		}), e.clear());
	}
	settled() {
		return (this.#i ??= p()).promise;
	}
	static ensure() {
		if (D === null) {
			let t = D = new e();
			nr === null && !lr && mt(() => {
				t.started || t.flush();
			});
		}
		return D;
	}
	activate() {
		D = this, k = this, gr !== this.id && (gr = null), O = sr = null;
	}
	with_view(e) {
		return k === this ? e() : mi(() => (this.activate(), e()));
	}
	get_record(e) {
		return this.records?.get(e);
	}
	mark(e, t, n = null) {
		var r = e.reactions;
		if (r !== null) {
			var i = sn(), a = r.length;
			if ((mr += a) > 1e5 && pr === null && (pr = new Set()), pr !== null) {
				if (pr.has(e)) return;
				pr.add(e);
			}
			for (var o = 0; o < a; o++) {
				var s = r[o], c = s.f;
				if (i || s !== L) {
					var l = (c & g) === 0;
					if (ps && c & 131072) this.is_fork || (l && _t(s, t), gi.add(s));
					else if (c & 2) {
						l && _t(s, t);
						var u = s;
						sr?.delete(u), this.mark(u, _, n);
					} else if (l) {
						var d = s;
						c & 16 && ci !== null && (_t(d, t), ci.add(d)), n === null ? this.schedule(d, t) : (_t(d, t), n.push(d));
					}
				}
			}
		}
	}
	schedule(e, t) {
		cr = e, nr === this || !this.started && !this.is_fork && e === I || !this.started && !this.is_fork && this.prev === null && this.next === null && k === null ? this.#x(e, t) : (e.f & 2097152 || (t = _), this.#v(e, t));
	}
	#x(e, t) {
		e.f & 2048 || _t(e, t), this.#o.push(e);
	}
	#S(e = !1) {
		var t = this.records;
		if (t !== null) {
			this.records = null;
			for (let [n, r] of t) n.f & 16386 || (e && td(n, r), rd(n));
		}
	}
	#C() {
		if (this.linked) {
			var e = this.prev, t = this.next;
			e === null ? er = t : e.next = t, t === null ? tr = e : t.prev = e, this.linked = !1, this.#S();
		}
	}
};
function ri(e) {
	return ii(e);
}
function ii(e) {
	var t = lr, n = k === D ? null : k;
	lr = !0;
	try {
		var r;
		for (e && (ii(), r = e());;) {
			if (ht(), D === null) return r;
			D.flush();
		}
	} finally {
		lr = t, k = n;
	}
}
function ai() {
	try {
		lt();
	} catch (e) {
		ss(e, cr);
	}
}
var oi = !1, si = null, ci = null, li = null;
function ui(e) {
	if ((e.f & 32772) != 4) return !1;
	for (var t = e.b; t !== null; t = t.parent) if (t.is_pending) return t.defer_effect(e), !0;
	return !1;
}
function di(e, t = null) {
	var n = e.length;
	if (n === 0) return t;
	for (var r = 0; r < n;) {
		var i = e[r++];
		if (!(i.f & 24576) && !D?.is_skipped(i) && !ui(i) && uu(i)) {
			ci = new Set();
			var a = fl;
			if (sd(i), i.edges === null && i.first === null && i.nodes === null && i.teardown === null && i.ac === null && oc(i), ci?.size > 0) {
				var o = rr;
				t !== null && ar(t);
				var s = li;
				li = new Map(t);
				try {
					for (let e of ci) {
						if (e.f & 24576 || D?.is_skipped(e)) continue;
						let t = [e], n = e.parent;
						for (; n !== null;) ci.has(n) && (ci.delete(n), t.push(n)), n = n.parent;
						for (let e = t.length - 1; e >= 0; e--) {
							let n = t[e];
							n.f & 24576 || D?.is_skipped(n) || sd(n);
						}
					}
				} finally {
					li = s, ci?.clear(), rr = o;
				}
			}
			if (fl !== a && D !== null && si !== null) for (let e of si) {
				var c = D.current.get(e);
				c !== void 0 && c.wv > a && (t ??= new Map()).set(e, c);
			}
		}
		si?.clear();
	}
	return ci = null, t;
}
function fi(e, t) {
	for (var n = e.next; n !== null && (n.is_fork || !n.current.has(t));) n = n.next;
	return n;
}
function pi(e, t) {
	tu(), e.v = t.v, e.wv = t.wv, e.f = t.e ? e.f | se : e.f & ~se, e.f & 2 && (e.f |= b, en(e));
}
function mi(e) {
	var t = O, n = sr, r = k;
	O = sr = k = null;
	try {
		return e();
	} finally {
		O = t, sr = n, k = r;
	}
}
function hi(e, t) {
	if (!(t !== 0 && e.f & 32 && e.wv < t)) {
		_t(e, h);
		for (var n = e.first; n !== null;) hi(n, t), n = n.next;
	}
}
// node_modules/svelte/src/internal/client/reactivity/sources.js
var gi = new Set(), _i = 0;
function ea(e, t) {
	return {
		f: 0,
		v: e,
		reactions: null,
		equals: st,
		rv: 0,
		wv: 0
	};
}
function A(e, t) {
	let n = ea(e, t);
	return sl(n), n;
}
function ta(e, t = !1, n = !0) {
	let r = ea(e);
	return t || (r.equals = ct), r;
}
function na(e) {
	I !== null && (!rl || I.f & 131072) && sn() && I.f & 4325394 && (ol === null || !ol.has(e)) && function() {
		throw Error("https://svelte.dev/e/state_unsafe_mutation");
	}();
}
function j(e, t, n = !1) {
	return na(e), ra(e, t, n);
}
function ra(e, t, n = !1) {
	return ia(e, n ? ua(t) : t, dr);
}
function ia(e, t, n = null) {
	var r = e.equals(t) && !(e.f & 8388608), i = O?.get(e);
	if (!r || i !== void 0 && (i.e || !e.equals.call(i, t))) {
		var a = ni.ensure();
		(e.f & 67110914) == 2050 && mn(e), a.capture(e, t, r, !1, n), sn() && L !== null && L.f & 1024 && !(L.f & 96) && (dl === null ? function(e) {
			dl = e;
		}([e]) : dl.push(e));
	} else gc && or(e);
	return t;
}
function aa() {
	mi(oa);
}
function oa() {
	for (let e of gi) {
		e.f & 1024 && _t(e, _);
		let t;
		try {
			t = uu(e);
		} catch {
			t = !0;
		}
		t && sd(e);
	}
	gi.clear();
}
function sa(e) {
	ra(e, e.v + 1);
}
function ca(e) {
	return (O?.get(e) ?? e).v;
}
function la(e) {
	return ((gc && e.wv <= _c ? rr?.reverted_values.get(e) : void 0) ?? O?.get(e) ?? e).v;
}
function ua(t) {
	if (typeof t != "object" || !t || ce in t || le in t) return t;
	let n = l(t);
	if (n !== s && n !== c) return t;
	var r = new Map(), i = e(t), o = A(0), u = null, d = ml, f = (e) => {
		if (ml === d) return e();
		var t = I, n = ml;
		il(null), hl(d);
		var r = e();
		return il(t), hl(n), r;
	};
	i && r.set("length", A(t.length, u));
	var p = (e, t) => f(() => {
		var e = t?.writable ? t.value : x, n = A(e, u);
		try {
			n.v = ua(e);
		} catch {}
		return n;
	});
	return new Proxy(t, {
		defineProperty(e, t, n) {
			"value" in n && n.configurable !== !1 && n.enumerable !== !1 && n.writable !== !1 || function() {
				throw Error("https://svelte.dev/e/state_descriptors_fixed");
			}(), na(o);
			var i = r.get(t);
			return i === void 0 ? f(() => {
				var e = A(n.value, u);
				return r.set(t, e), e;
			}) : ra(i, n.value, !0), !0;
		},
		deleteProperty(e, t) {
			na(o);
			var n = r.get(t);
			return n === void 0 && t in e && (n = p(t, a(e, t)), r.set(t, n)), n !== void 0 && (ra(n, x), sa(o)), !0;
		},
		get(e, n, i) {
			if (n === ce) return t;
			var o = r.get(n), s = n in e;
			if (o === void 0 && (!s || a(e, n)?.writable) && (o = f(() => A(ua(s ? e[n] : x), u)), r.set(n, o)), o !== void 0) {
				var c = R(o);
				return c === x ? void 0 : c;
			}
			return Reflect.get(e, n, i);
		},
		getOwnPropertyDescriptor(e, t) {
			this.has?.(e, t);
			var n = Reflect.getOwnPropertyDescriptor(e, t), i = r.get(t);
			if (i !== void 0) {
				var a = R(i);
				if (a === x) return;
				if (n && "value" in n) n.value = a;
				else return {
					enumerable: !0,
					configurable: !0,
					value: a,
					writable: !0
				};
			}
			return n;
		},
		has(e, t) {
			if (t === ce) return !0;
			var n = r.get(t), i = n === void 0 && Reflect.has(e, t);
			return n !== void 0 || (L !== null || I !== null) && (!i || a(e, t)?.writable) ? (n === void 0 && (n = f(() => A(i ? ua(e[t]) : x, u)), r.set(t, n)), R(n) !== x) : i;
		},
		set(e, t, n, s) {
			na(o);
			var c = r.get(t), l = t in e;
			if (i && t === "length") for (var u = n; u < ca(c); u += 1) {
				var d = r.get(u + "");
				d === void 0 && u in e && (d = p(u + "", a(e, u)), r.set(u + "", d)), d !== void 0 && ra(d, x);
			}
			var m = a(e, t);
			if (c === void 0) (!l || m?.writable) && (c = p(t, m), ra(c, ua(n)), r.set(t, c));
			else {
				l = ca(c) !== x;
				var h = f(() => ua(n));
				ra(c, h);
			}
			if (m?.set && m.set.call(s, n), !l) {
				if (i && typeof t == "string") {
					var g = r.get("length"), _ = Number(t);
					Number.isInteger(_) && _ >= ca(g) && ra(g, _ + 1);
				}
				sa(o);
			}
			return !0;
		},
		ownKeys(e) {
			R(o);
			var t = Reflect.ownKeys(e).filter((e) => {
				var t = r.get(e);
				return t === void 0 || la(t) !== x;
			});
			for (var [n, i] of r) la(i) !== x && !(n in e) && t.push(n);
			return t;
		},
		setPrototypeOf() {
			throw Error("https://svelte.dev/e/state_prototype_fixed");
		}
	});
}
function da(e) {
	try {
		if (typeof e == "object" && e && ce in e) return e[ce];
	} catch {}
	return e;
}
function fa(e, t) {
	return Object.is(da(e), da(t));
}
// node_modules/svelte/src/internal/client/dom/operations.js
var pa, ma = ut, ha = ut;
function ga() {
	return document.createTextNode("");
}
function _a() {
	return document.createTextNode("");
}
function eo(e) {
	return ma.call(e);
}
function to(e) {
	return ha.call(e);
}
function M(e, t) {
	if (!S) return eo(e);
	var n = eo(w);
	if (n === null) n = mo(w, ga());
	else if (t && lo(n) !== 3) {
		var r = ga();
		return ho(n, r), nt(r), r;
	}
	return t && co(n), nt(n), n;
}
function no(e, t = !1) {
	if (!S) {
		var n = eo(e);
		return n instanceof Comment && _o(n) === "" ? to(n) : n;
	}
	if (t) {
		if (lo(w) !== 3) {
			var r = ga();
			return w && ho(w, r), nt(r), r;
		}
		co(w);
	}
	return w;
}
function N(e, t = !1) {
	if (!S) return eo(e);
	var n = M(e, t);
	return T(e), n;
}
function P(e, t = 1, n = !1) {
	let r = S ? w : e;
	for (var i; t--;) i = r, r = to(r);
	if (!S) return r;
	if (n) {
		if (lo(r) !== 3) {
			var a = ga();
			return r === null ? i && function(e, t) {
				e.after(t);
			}(i, a) : ho(r, a), nt(a), a;
		}
		co(r);
	}
	return nt(r), r;
}
function ro() {
	return li !== null && (L.f & te) !== 0;
}
function io(e, t, n) {
	return t == null || t === "http://www.w3.org/1999/xhtml" ? n ? document.createElement(e, { is: n }) : document.createElement(e) : n ? document.createElementNS(t, e, { is: n }) : document.createElementNS(t, e);
}
function ao() {
	return document.createDocumentFragment();
}
function oo(e = "") {
	return document.createComment(e);
}
function so(e, t, n = "") {
	if (t.startsWith("xlink:")) e.setAttributeNS("http://www.w3.org/1999/xlink", t, n);
	else return e.setAttribute(t, n);
}
function co(e) {
	if (e.nodeValue.length < 65536) return;
	let t = e.nextSibling;
	for (; t !== null && lo(t) === 3;) t.remove(), e.nodeValue += t.nodeValue, t = e.nextSibling;
}
function lo(e) {
	if (e != null) return e.nodeType;
}
function uo(e) {
	return e.nodeName;
}
function fo(e) {
	return e.lastChild;
}
function po(e) {
	return e.parentNode;
}
function mo(e, t) {
	return e.appendChild(t);
}
function ho(e, t) {
	e.before(t);
}
function go(e) {
	e.remove();
}
function _o(e) {
	return e.nodeValue;
}
function es(e, t) {
	return e.getAttribute(t);
}
function ts(e, t) {
	e.removeAttribute(t);
}
function ns(e, t) {
	return e.hasAttribute(t);
}
function rs(e, t) {
	return document.importNode(e, t);
}
function is(e, t, n, r) {
	e.addEventListener(t, n, r);
}
function as(e, t, n) {
	e.classList.toggle(t, n);
}
// node_modules/svelte/src/internal/client/error-handling.js
function os(e) {
	var t = L;
	if (t === null) return e;
	if (!(t.f & 32768) && !(t.f & 4)) throw e;
	ss(e, t);
}
function ss(e, t) {
	if (e === _e) throw e;
	if (!(t !== null && t.f & 16384)) {
		for (; t !== null;) {
			if (t.f & 128 && !(t.f & 33570816)) {
				if (!(t.f & 32768)) throw e;
				try {
					t.b.error(e);
					return;
				} catch (t) {
					e = t;
				}
			}
			t = t.parent;
		}
		throw e;
	}
}
// node_modules/svelte/src/internal/client/reactivity/effects.js
function cs(e) {
	L === null && (I === null && function(e) {
		throw Error("https://svelte.dev/e/effect_orphan");
	}(e), function() {
		throw Error("https://svelte.dev/e/effect_in_unowned_derived");
	}()), gc && function(e) {
		throw Error("https://svelte.dev/e/effect_in_teardown");
	}(e);
}
function ls(e, t) {
	var n = L;
	n !== null && n.f & 8192 && (e |= v);
	var r = {
		ctx: tn,
		deps: null,
		dv: null,
		edges: null,
		nodes: null,
		f: e | g | 512,
		first: null,
		fn: t,
		last: null,
		next: null,
		parent: n,
		b: n && n.b,
		prev: null,
		teardown: null,
		wv: 0,
		ac: null,
		r: cn
	}, i = r;
	if (e & 4) ur === null ? ni.ensure().schedule(r, g) : ur.push(r);
	else if (t !== null) {
		try {
			sd(r);
		} catch (e) {
			throw ic(r), e;
		}
		i.edges === null && i.teardown === null && i.nodes === null && i.first === i.last && !(i.f & 524288) && (i = i.first, e & 16 && e & 65536 && i !== null && (i.f |= ne));
	}
	if (i !== null && (i.parent = n, n !== null && function(e, t) {
		var n = t.last;
		n === null ? t.last = t.first = e : (n.next = e, e.prev = n, t.last = e);
	}(i, n), I !== null && I.f & 2 && !(e & 64))) {
		var a = I;
		(a.effects ??= []).push(i);
	}
	return r;
}
function us(e) {
	let t = ls(8, null);
	return _t(t, h), t.teardown = e, t;
}
function ds(e) {
	cs("$effect");
	var t = L.f;
	if (!I && t & 32 && tn !== null && !tn.i) {
		var n = tn;
		(n.e ??= []).push(e);
	} else return fs(e);
}
function fs(e) {
	return ls(4, e);
}
var ps = !1;
function ms(e) {
	ni.ensure();
	let t = ls(64 | re, e);
	return (e = {}) => new Promise((n) => {
		e.outro ? sc(t, () => {
			ic(t), n(void 0);
		}) : (ic(t), n(void 0));
	});
}
function hs(e, t = 0) {
	return ls(8 | t, e);
}
function F(e, t = [], n = [], r = []) {
	(function(e, t, n, r) {
		r(t.map(sn() ? dn : fn));
	})(r, t, n, (t) => {
		ls(8, () => {
			e(...t.map(R));
		});
	});
}
function gs(e, t = 0) {
	return ls(16 | t, e);
}
function _s(e) {
	return ls(32 | re, e);
}
function ec(e) {
	var t = e.teardown;
	if (t !== null) {
		e.teardown = null;
		let n = gc, r = _c, i = rr, a = I;
		el(!0), il(null);
		try {
			t.call(null);
		} catch (t) {
			ss(t, e.parent);
		} finally {
			el(n, r), ir(i), il(a);
		}
	}
}
function tc(e, t = !1, n = null) {
	var r = n === null ? e.first : n.next;
	for (n === null && (e.first = e.last = null); r !== null;) {
		var i = r.next;
		r.f & 64 ? (n !== null && oc(r), rc(r)) : ic(r, t), r = i;
	}
}
function nc(e) {
	for (var t = e.first; t !== null;) {
		var n = t.next;
		t.f & 64 ? (oc(t), rc(t)) : t.f & 32 || ic(t), t = n;
	}
}
function rc(e) {
	e.parent = e.prev = e.next = null, function(e) {
		for (let t = ti.length - 1; t >= 0; t--) e.wv >= ti[t] && ei[t].push(e);
	}(e);
}
function ic(e, t = !0) {
	var n = !1;
	try {
		(t || e.f & 262144) && e.nodes !== null && e.nodes.end !== null && (ac(e.nodes.start, e.nodes.end), n = !0), e.f |= y, tc(e, t && !n), od(e);
		var r = e.nodes && e.nodes.t;
		if (r !== null) for (let e of r) e.stop();
		ec(e);
	} finally {}
	e.f ^= y, e.f |= ee;
	var i = e.parent;
	i !== null && i.first !== null && oc(e), e.next = e.prev = e.teardown = e.ctx = e.deps = e.dv = e.edges = e.fn = e.nodes = e.ac = e.b = e.r = null;
}
function ac(e, t) {
	for (; e !== null;) {
		var n = e === t ? null : to(e);
		go(e), e = n;
	}
}
function oc(e) {
	var t = e.parent, n = e.prev, r = e.next;
	n !== null && (n.next = r), r !== null && (r.prev = n), t !== null && (t.first === e && (t.first = r), t.last === e && (t.last = n));
}
function sc(e, t, n = !0) {
	var r = [];
	e.f |= 256, cc(e, r, !0);
	var i = () => {
		n && ic(e), t && t();
	}, a = r.length;
	if (a > 0) {
		var o = rr, s = () => {
			if (!--a) {
				var e = rr;
				try {
					o && (o.derived_cache.clear(), ir(o)), i();
				} finally {
					o && ir(e);
				}
			}
		};
		for (var c of r) c.out(s);
	} else i();
}
function cc(e, t, n) {
	if (!(e.f & 8192)) {
		e.f ^= v;
		var r = e.nodes && e.nodes.t;
		if (r !== null) for (let e of r) (e.is_global || n) && t.push(e);
		for (var i = e.first; i !== null;) {
			var a = i.next;
			if (!(i.f & 33554496)) {
				var o = !!(i.f & 65536) || !!(i.f & 32) && !!(e.f & 16);
				cc(i, t, o ? n : !1);
			}
			i = a;
		}
	}
}
function lc(e) {
	if (e.f & 8448) {
		var t = (e.f & ie) === 0;
		t && (e.f &= -257), uc(e, !0, t);
	}
}
function uc(e, t, n) {
	e.f &= ~v, e.f & 1024 || ni.ensure().schedule(e, _);
	for (var r = e.first; r !== null;) {
		var i = r.next, a = !!(r.f & 65536) || !!(r.f & 32);
		r.f & 33554752 || uc(r, a ? t : !1, n), r = i;
	}
	var o = e.nodes && e.nodes.t;
	if (n && o !== null) for (let e of o) (e.is_global || t) && e.in();
}
function dc(e, t) {
	if (e.nodes) try {
		for (var n = e.nodes.start, r = e.nodes.end; n !== null;) {
			var i = n === r ? null : to(n);
			mo(t, n), n = i;
		}
	} finally {}
}
// node_modules/svelte/src/internal/client/legacy.js
var fc = null, pc = !1;
function mc() {
	pc || (pc = !0, is(document, "reset", (e) => {
		Promise.resolve().then(() => {
			if (!e.defaultPrevented) for (let t of e.target.elements) t[he]?.();
		});
	}, { capture: !0 }));
}
// node_modules/svelte/src/internal/client/dom/elements/bindings/shared.js
function hc(e) {
	var t = I, n = L;
	il(null), al(null);
	try {
		return e();
	} finally {
		il(t), al(n);
	}
}
// node_modules/svelte/src/internal/client/runtime.js
var gc = !1, _c = 0;
function el(e, t = fl) {
	gc = e, _c = t;
}
var tl = {
	v: void 0,
	wv: 0,
	e: !1,
	assigned: !1
}, I = null, nl = null, rl = !1;
function il(e) {
	I = e;
}
var L = null;
function al(e) {
	L = e;
}
var ol = null;
function sl(e) {
	I !== null && (I.f & 2097152 || I.f & 2) && (ol ??= new Set()).add(e);
}
var cl = null, ll = 0, ul = null, dl = null, fl = 1, pl = 0, ml = pl;
function hl(e) {
	ml = e;
}
var gl = 0, _l = null, eu = 0;
function tu() {
	gl !== 0 && (_l?.clear(), eu++);
}
function nu() {
	gl = 0, _l = null;
}
function ru(e = !1) {
	return e || tu(), ++fl;
}
function iu(e) {
	return O === null ? (hn(e), e.wv) : e.f & 2 ? gn(e).wv : (O.get(e) ?? e).wv;
}
function au(e, t, n = null) {
	if (e !== null) {
		gl !== 0 && O !== null && (gl += t.length) > 1e5 && (_l ??= new Map());
		for (var r = 0; r < t.length; r++) {
			var i = iu(e[r]);
			if (lu(n)) return !0;
			if (i !== t[r]) return !1;
		}
	}
	return !0;
}
function ou(e, t, n = null, r = null) {
	if (e !== null) for (var i = 0; i < e.length; i++) {
		if (lu(n)) return !1;
		var a = e[i];
		if (a.f & 2) {
			var o = a;
			if (O === null ? hn(a) : o = gn(a), lu(n)) return !1;
			if (o.wv > t) {
				if (o === a ? a.f & 67108864 : !("dv" in o)) return !0;
				if (r === null) r = new Set();
				else if (r.has(o)) continue;
				if (ou(o.deps, t, n, r)) return !0;
				r.add(o);
			}
		} else if (iu(a) > t) return !0;
	}
	return !1;
}
function su(e) {
	return !!(e.f & 4194320) && k?.get_record(e) || e;
}
function cu(e) {
	var t = e.f & 2 ? e.parent : e;
	return lu(t) ? null : t;
}
function lu(e) {
	return e !== null && !!(e.f & 16384);
}
function uu(e) {
	var t = e.f;
	if (!(t & 6144)) return !1;
	if ((t & 67110912) == 2048) return !0;
	var n = cu(e);
	if (t & 67108864) {
		if (ou(e.deps, e.wv, n)) return !0;
	} else {
		var r = su(e), i = r.deps, a = r.dv;
		if (a === null) return !0;
		if (O === null) {
			var o = gl !== 0, s = eu;
			if (o && (gl += a.length) > 1e5 && (_l ??= new Map(), !(t & 512) && _l.get(e) === null)) return !1;
			if (!au(i, a, n)) return !0;
			o && (t & 514) == 2 && s === eu && !lu(n) && _l?.set(e, null);
		} else if (!au(i, a, n)) return !0;
	}
	return lu(n) || t & 512 && _t(e, h), !1;
}
function du(e, t, n) {
	var r = e.reactions;
	if (r !== null && !(ol !== null && ol.has(e))) for (var i = n === void 0 ? g : _, a = 0; a < r.length; a++) {
		var o = r[a];
		if (o.f & 2) {
			var s = o;
			if ((n ??= new Set()).has(s)) continue;
			n.add(s), du(s, t, n);
		} else t === o && ni.ensure().schedule(t, i);
	}
}
var fu = null;
function pu(e) {
	var t = cl, n = ll, r = ul, i = dl, a = I, o = nl, s = ol, c = tn, l = rl, u = ml, d = e.f;
	cl = null, ll = 0, dl = ul = null, I = d & 96 ? null : e, ol = null, nl = e, nn(e.ctx), rl = !1, ml = ++pl;
	var f = fu;
	fu = null;
	try {
		e.f |= ae;
		var p = (0, e.fn)();
		if (e.f |= te, mu(e, d, p, !1), sn() && dl !== null && !rl && (cl !== null || ll > 0) && !(e.f & 6146)) for (var m = 0; m < dl.length; m++) du(dl[m], e);
		return a !== null && a !== e && dl !== null && (i === null ? i = dl : i.push(...dl)), p;
	} catch (t) {
		var h = t;
		try {
			h = os(t);
		} finally {
			mu(e, d, h, h === t);
		}
		return h;
	} finally {
		if (fu?.signal, o !== null && o !== e) {
			if (pl++, o.deps !== null) for (let e = 0; e < n; e += 1) o.deps[e].rv = pl;
			if (t !== null) for (let e of t) e.rv = pl;
		}
		e.f ^= ae, cl = t, ll = n, ul = r, dl = i, I = a, nl = o, ol = s, nn(c), rl = l, ml = u, fu = f;
	}
}
function mu(e, t, n, r) {
	var i = e.deps, a = ll + (cl === null ? 0 : cl.length), o = e.dv;
	if (!(e.f & 16384)) {
		if (t & 2 && gc) {
			for (var s = 0, c = 0; c < a; c++) {
				var l = c < ll ? i[c] : cl[c - ll];
				s = Math.max(s, dd(l));
			}
			tl = {
				v: n,
				wv: s,
				e: r,
				assigned: (t & b) !== 0
			};
		} else if (t & 2 && O === null && er !== null && er.next !== null && _u(e, t), cl === null && O === null && o !== null && a === i?.length && e.edges === i && !(t & 4194320)) {
			for (var u = 0; u < a; u++) o[u] = i[u].wv;
			o.length !== a && (o.length = a), t & 2 && hu(e, n, r);
		} else gu(e, t, a, n, r);
	}
}
function hu(e, t, n) {
	var r = e.f & ~b;
	(n || r & 8388608 || !e.equals(t)) && (e.v = t, e.wv = ru(!0), r = n ? r | se : r & ~se), e.f = r, en(e);
}
function gu(e, t, r, i, a) {
	var o = !(t & 4194304) && (t & 32784) != 32784 ? !1 : k !== null && k === D;
	if (O !== null && t & 2) {
		var s = O.get(e);
		s !== void 0 && s.wv !== e.wv && (o = !0);
	}
	var c = e.deps, l = c;
	(cl !== null || ll !== c?.length) && (l = ll === 0 ? cl : c.slice(0, ll).concat(cl ?? []));
	for (var u = !o && O === null && e.dv !== null ? e.dv : [], d = 0; d < r; d++) {
		var f = l[d];
		u[d] = ed(f), O !== null && t & 2 && (u[d] !== f.wv || (f.f & 1026) == 2) && (o = !0);
	}
	u.length !== r && (u.length = r), !o && O !== null && t & 2 && _u(e, t);
	var p = o || nd(e), m = I !== null && !rl && !!(e.f & 512), h = e.edges;
	if (o && h !== null) {
		if (cl !== null) {
			e.edges = h = h.slice();
			for (f of cl) n.call(h, f) || (h.push(f), m && (f.reactions ??= []).push(e));
		}
	} else if (!p && h === c) {
		if (h !== null) for (d = ll; d < h.length; d++) ad(e, h[d]);
		if (m && cl !== null) for (f of cl) (f.reactions ??= []).push(e);
		e.edges = l;
	} else {
		var g = new Set(l);
		if (p) for (var _ = er; _ !== null; _ = _.next) for (f of _.records?.get(e)?.deps ?? []) g.add(f);
		var v = p ? Array.from(g) : l;
		for (f of h ?? []) g.delete(f) || ad(e, f);
		if (m) for (f of g) (f.reactions ??= []).push(e);
		e.edges = v;
	}
	if (o) {
		var ee = k;
		(ee.records ??= new Map()).set(e, t & 2 ? {
			deps: l,
			dv: u,
			v: i,
			e: a,
			wv: function(e, t, n, r) {
				return e.wv;
			}(e, ee, i, a),
			ac: fu
		} : {
			deps: l,
			dv: u,
			ac: fu
		});
	} else e.deps = l, e.dv = u, t & 2 && (hu(e, i, a), k?.records?.delete(e));
}
function _u(e, t) {
	var n = e.dv;
	if (!(n === null || n.length === 0 || t & 67108864)) for (var r, i = er; i !== null; i = i.next) i !== k && !i.records?.has(e) && (r ??= {
		deps: e.deps,
		dv: n.slice(),
		v: e.v,
		wv: e.wv,
		e: (t & se) !== 0
	}, (i.records ??= new Map()).set(e, r));
}
function ed(e) {
	if (O === null) return e.wv;
	if (e.f & 2) {
		var t = sr.get(e);
		return t === void 0 ? ul?.get(e) ?? -1 : t.wv;
	}
	return (O.get(e) ?? e).wv;
}
function td(e, t) {
	if (e.deps = t.deps, e.dv = e.f & 2 ? t.dv.slice() : t.dv, e.f & 2) {
		var n = e;
		n.v = t.v, n.wv = t.wv, n.f = (t.e ? n.f | se : n.f & ~se) & ~b, en(n);
	}
	e.ac = t.ac ?? null, t.ac = null;
}
function nd(e) {
	for (var t = er; t !== null; t = t.next) if (t.records?.has(e)) return !0;
	return !1;
}
function rd(e) {
	var t = e.edges, r = e.deps;
	if (!(t === r || nd(e))) {
		for (var i of t) r !== null && n.call(r, i) || ad(e, i);
		e.edges = r;
	}
}
function id(e, t) {
	var r = e.reactions ??= [];
	n.call(r, t) || r.push(t);
}
function ad(e, r) {
	let i = r.reactions;
	if (i !== null) {
		var a = t.call(i, e);
		if (a !== -1) {
			var o = i.length - 1;
			o === 0 ? i = r.reactions = null : (i[a] = i[o], i.pop());
		}
	}
	if (i === null && r.f & 2 && (cl === null || !n.call(cl, r))) {
		var s = r;
		s.f & 512 && (s.f ^= 512, sr?.delete(s)), s.v !== x && en(s), function(e) {
			if (e.effects !== null) for (let t of e.effects) (t.teardown || t.f & 0x8000000) && (t.teardown?.(), t.fn !== null && (t.teardown = d), od(t), tc(t));
		}(s), od(s);
	}
}
function od(e) {
	var t = e.edges;
	if (t !== null) for (var n = 0; n < t.length; n++) ad(e, t[n]);
}
function sd(e) {
	var t = e.f;
	if (!(t & 16384)) {
		_t(e, h);
		var n = L;
		L = e;
		try {
			if (t & 16777232 ? nc(e) : tc(e), ec(e), e.f & 16384) return;
			var r = pu(e);
			e.teardown = typeof r == "function" ? r : null, t & 96 || (e.wv = fl);
		} finally {
			L = n;
		}
	}
}
async function cd() {
	await Promise.resolve(), ri();
}
function R(e) {
	var t = e.f, r = !!(t & 2), i = !1;
	fc?.add(e);
	var a = null;
	if (I !== null && !rl && !(L !== null && L.f & 16384) && (ol === null || !ol.has(e))) {
		i = r && !(e.f & 512) && !!(I.f & 512);
		var o = I.deps;
		if (I.f & 2097152) e.rv < pl && (e.rv = pl, cl === null && o !== null && o[ll] === e ? ll++ : cl === null ? cl = [e] : cl.push(e));
		else {
			a = I;
			var s = I.edges;
			s !== null && n.call(s, e) || (I.edges = s === null ? [e] : [...s, e]), id(e, I);
		}
	}
	if (gc) {
		var c = ud(e);
		if (c !== void 0) {
			if (c.e) throw c.v;
			return c.v;
		}
	}
	var l;
	if (r) {
		var u = e, d = (u.f & te) === 0;
		if (i && (u.f |= 512), !(t & 512) && !d && gl === 0) {
			gl = 1;
			try {
				O === null ? hn(u) : l = gn(u);
			} finally {
				nu();
			}
		} else O === null ? hn(u) : l = gn(u);
		if (l !== void 0 && !(u.f & 512) && I !== null && !rl && I.f & 2097152) {
			var f = (ul ??= new Map()).get(u);
			ul.set(u, f === void 0 || f === l.wv ? l.wv : -1);
		}
		i && !d && (_n(u), ld(u));
	} else O !== null && (l = O.get(e));
	if (a !== null && function(e, t, r) {
		var i = su(e), a = i.deps;
		i.dv === null || a !== null && n.call(a, t) || (i.deps = a === null ? [t] : [...a, t], i.dv.push(r));
	}(a, e, l === void 0 ? e.wv : l.wv), l !== void 0 && l !== e) {
		if (l.e) throw l.v;
		return l.v;
	}
	if (e.f & 8388608) throw e.v;
	return e.v;
}
function ld(e) {
	if (e.f |= 512, e.edges !== null) for (let t of e.edges) id(t, e), t.f & 2 && !(t.f & 512) && (_n(t), ld(t));
}
function ud(e) {
	var t = e.wv > _c ? void 0 : rr?.reverted_values.get(e);
	if (!(e.f & 2)) return t;
	var n = e, r = (rr ?? ar()).derived_cache, i = r.get(n);
	if (i !== void 0) return i;
	var a = t ?? O?.get(n), o = a === void 0 ? (n.f & b) !== 0 : a.assigned, s = a === void 0 && !o ? n.dv : null, c = n.deps ?? [], l = o || s !== null, u = s?.length ?? c.length;
	a ??= {
		v: n.v,
		wv: n.wv,
		e: (n.f & se) !== 0,
		assigned: (n.f & b) !== 0
	};
	for (var d = 0; l && d < u; d++) {
		var f = dd(c[d]);
		l = s === null ? f <= a.wv : f === s[d];
	}
	return l ? i = a : (mn(n), i = tl, a.wv < i.wv && !a.e && !i.e && n.equals.call(a, i.v) && (i.wv = a.wv)), r.set(n, i), i;
}
function dd(e) {
	return (ud(e) ?? O?.get(e) ?? e).wv;
}
function fd(e) {
	var t = rl;
	try {
		return rl = !0, e();
	} finally {
		rl = t;
	}
}
[..."allowfullscreen.async.autofocus.autoplay.checked.controls.default.disabled.formnovalidate.indeterminate.inert.ismap.loop.multiple.muted.nomodule.novalidate.open.playsinline.readonly.required.reversed.seamless.selected.webkitdirectory.defer.disablepictureinpicture.disableremoteplayback".split(".")];
var pd = ["touchstart", "touchmove"];
function md(e) {
	return pd.includes(e);
}
// node_modules/svelte/src/internal/client/dom/elements/events.js
var hd = Symbol("events"), gd = Symbol("propagation stopped at"), _d = new Set(), ef = new Set();
function tf(e) {
	if (!S) return;
	ts(e, "onload"), ts(e, "onerror");
	let t = e.__e;
	t !== void 0 && (e.__e = void 0, queueMicrotask(() => {
		e.isConnected && function(e, t) {
			return e.dispatchEvent(t);
		}(e, t);
	}));
}
function nf(e, t, n, r = {}) {
	var i = cn != null;
	function a(...e) {
		if (i) return hc(() => n?.apply(this, e));
		var a = e[0];
		if (r.capture || uf.call(t, a), r.capture || a[gd] !== t) return hc(() => n?.call(this, a));
	}
	return is(t, e, a, r), a;
}
function rf(e, t, n, r, i) {
	var a = {
		capture: r,
		passive: i
	}, o = nf(e, t, n, a);
	cn == null && (t === document.body || t === window || t === document || t instanceof HTMLMediaElement) && us(() => {
		{
			let n = t, r = e, i = o, s = a;
			n.removeEventListener(r, i, s);
		}
	});
}
function z(e, t, n) {
	(t[hd] ??= {})[e] = n;
}
function af(e) {
	for (var t = 0; t < e.length; t++) _d.add(e[t]);
	for (var n of ef) n(e);
}
var of = new Map();
function sf(e) {
	var t = new Set(), n = (n) => {
		for (var r = 0; r < n.length; r++) {
			var i = n[r];
			if (!t.has(i)) {
				t.add(i);
				var a = md(i);
				for (let t of [e, document]) {
					var o = of.get(t);
					o === void 0 && (o = new Map(), of.set(t, o));
					var s = o.get(i);
					s === void 0 ? (t.addEventListener(i, uf, { passive: a }), o.set(i, 1)) : o.set(i, s + 1);
				}
			}
		}
	};
	return n(r(_d)), ef.add(n), () => {
		for (var r of t) for (let t of [e, document]) {
			var i = of.get(t), a = i.get(r);
			--a == 0 ? (t.removeEventListener(r, uf), i.delete(r), i.size === 0 && of.delete(t)) : i.set(r, a);
		}
		ef.delete(n);
	};
}
var cf = null, lf = !1;
function uf(e) {
	var t = this, n = e.cancelBubble;
	if (!(n && e[gd] === t)) {
		n || delete e[gd];
		var r = t.ownerDocument, a = e.type, o = e.composedPath?.() || [], s = o[0] || e.target;
		cf = e, lf || (lf = !0, setTimeout(() => {
			lf = !1, cf = null;
		}));
		var c = 0, l = cf === e && e[hd];
		if (l) {
			var u = o.indexOf(l);
			if (u !== -1 && (t === document || t === window)) {
				e[hd] = t;
				return;
			}
			var d = o.indexOf(t);
			if (d === -1) return;
			u <= d && (c = u);
		}
		if ((s = o[c] || e.target) !== t) {
			i(e, "currentTarget", {
				configurable: !0,
				get() {
					return s || r;
				}
			});
			var f = I, p = L;
			il(null), al(null);
			try {
				for (var m, h = []; s !== null && s !== t;) {
					try {
						var g = s[hd]?.[a];
						g == null || s.disabled && e.target !== s || g.call(s, e);
					} catch (e) {
						m ? h.push(e) : m = e;
					}
					if (e.cancelBubble) {
						n || (e[gd] = t);
						break;
					}
					c++, s = c < o.length ? o[c] : null;
				}
				if (m) {
					for (let e of h) queueMicrotask(() => {
						throw e;
					});
					throw m;
				}
			} finally {
				s = null, e[hd] = t, delete e.currentTarget, il(f), al(p);
			}
		}
	}
}
// node_modules/svelte/src/internal/client/dom/reconciler.js
var df = globalThis?.window?.trustedTypes && globalThis.window.trustedTypes.createPolicy("svelte-trusted-html", { createHTML: (e) => e });
function ff(e) {
	var t, n = io("template");
	return function(e, t) {
		e.innerHTML = t;
	}(n, (t = e.replaceAll("<!>", "<!---->"), df?.createHTML(t) ?? t)), n.content;
}
// node_modules/svelte/src/internal/client/dom/template.js
function pf(e, t) {
	var n = L;
	n.nodes === null && (n.nodes = {
		start: e,
		end: t,
		a: null,
		t: null
	});
}
function B(e, t) {
	var n = !!(t & 1), r, i = !e.startsWith("<!>");
	return () => {
		if (S) return pf(w, null), w;
		r === void 0 && (r = ff(i ? e : "<!>" + e), n || (r = eo(r)));
		var t = rs(r, !0);
		return n ? pf(eo(t), fo(t)) : pf(t, t), t;
	};
}
function mf(e, t, n = "svg") {
	var r = !e.startsWith("<!>"), i = !!(t & 1), a = `<${n}>${r ? e : "<!>" + e}</${n}>`, o;
	return () => {
		if (S) return pf(w, null), w;
		if (!o) {
			var e = eo(ff(a));
			if (i) for (o = ao(); eo(e);) mo(o, eo(e));
			else o = eo(e);
		}
		var t = rs(o, !0);
		return i ? pf(eo(t), fo(t)) : pf(t, t), t;
	};
}
function hf(e = "") {
	if (!S) {
		var t = function(e) {
			return document.createTextNode(e);
		}(e + "");
		return pf(t, t), t;
	}
	var n = w;
	return lo(n) === 3 ? co(n) : (ho(n, n = ga()), nt(n)), pf(n, n), n;
}
function gf() {
	if (S) return pf(w, null), w;
	var e = ao(), t = oo(""), n = _a();
	return mo(e, t), mo(e, n), pf(t, n), e;
}
function V(e, t) {
	if (S) {
		var n = L;
		n.f & 32768 && n.nodes.end !== null || (n.nodes.end = w), rt();
	} else e !== null && ho(e, t);
}
// node_modules/svelte/src/internal/client/dom/blocks/boundary.js
var _f = ne | re, ep = class {
	parent;
	is_pending = !1;
	transform_error;
	#e;
	#t = S ? w : null;
	#n;
	#r;
	#i;
	#a = null;
	#o = null;
	#s = null;
	#c = null;
	local_pending_count = 0;
	#l = [];
	effect_pending = null;
	effect_pending_subscriber = null;
	constructor(e, t, n, r) {
		this.#e = e, this.#n = t, this.#r = (e) => {
			var t = L;
			t.b = this, t.f |= 128, n(e);
		}, this.parent = L.b, this.transform_error = r ?? this.parent?.transform_error ?? ((e) => e), this.#i = gs(() => {
			if (S) {
				let e = ot(this.#t);
				if (rt(), e.startsWith("[?")) {
					let t = JSON.parse(e.slice(2));
					this.#d(t);
				} else this.#u();
			} else this.#m();
		}, _f), S && (this.#e = w);
	}
	#u() {
		var e = S;
		try {
			this.#a = _s(() => this.#r(this.#e));
		} catch (t) {
			e && C(!0), this.error(t);
		}
	}
	#d(e) {
		let t = this.#n.failed, { reset: n, invoke_onerror: r } = this.#f(e);
		mt(r), t && (this.#s = _s(() => {
			t(this.#e, () => e, () => n);
		}));
	}
	#f(e) {
		var t = !1, n = !1;
		let r = () => {
			this.#p() || (t ? tt() : (t = !0, n && dt(), this.#s !== null && sc(this.#s, () => {
				this.#s = null;
			}), this.#h(() => {
				this.#m();
			})));
		};
		return {
			reset: r,
			invoke_onerror: () => {
				if (!this.#p()) try {
					n = !0, this.#n.onerror?.(e, r), n = !1;
				} catch (e) {
					ss(e, this.#i && this.#i.parent);
				}
			}
		};
	}
	#p() {
		return (this.#i.f & (ee | y)) !== 0;
	}
	#m() {
		try {
			this.local_pending_count = 0, this.#a = _s(() => {
				this.#r(this.#e);
			}), ni.ensure();
		} catch (e) {
			this.error(e);
		}
	}
	defer_effect(e) {
		this.#l.push(e);
	}
	#h(e) {
		var t = L, n = I, r = tn;
		al(this.#i), il(this.#i), nn(this.#i.ctx);
		try {
			return ni.ensure().with_view(e);
		} finally {
			al(t), il(n), nn(r);
		}
	}
	is_ready(e) {
		return e.is_boundary_ready(this.#a);
	}
	reveal() {
		if (this.is_pending = !1, this.#o && sc(this.#o, () => {
			this.#o = null;
		}), this.#c) try {
			ho(this.#e, this.#c), this.#c = null;
		} finally {}
	}
	queue_effects(e) {
		for (let t of this.#l) _t(t, g), e.push(t);
		this.#l.length = 0;
	}
	update_effect_pending(e) {}
	error(e) {
		throw e;
	}
};
function H(e, t) {
	var n = t == null ? "" : typeof t == "object" ? `${t}` : t;
	n !== (e[me] ??= _o(e)) && (e[me] = n, function(e, t) {
		e.nodeValue = t;
	}(e, `${n}`));
}
function tp(e, { target: t, anchor: n, props: r = {}, events: i, context: a, intro: o = !0, transformError: s, renderer: c }) {
	var l = void 0, u = ms(() => {
		var o = n ?? mo(t, _a());
		new ep(o, { pending: () => {} }, (t) => {
			rn({});
			var n = tn;
			if (a && (n.c = a), i && (r.$$events = i), S && pf(t, null), l = e(t, r) || on(), S && (L.nodes.end = w, w === null || lo(w) !== 8 || _o(w) !== "]")) throw et(), _e;
			an();
		}, s);
		var u = c ? null : sf(t);
		return () => {
			if (u?.(), o !== n) {
				var e = po(o);
				e && function(e, t) {
					return e.removeChild(t);
				}(e, o);
			}
		};
	});
	return np.set(l, u), l;
}
var np = new WeakMap(), rp = class {
	anchor;
	#e = new Map();
	#t = new Map();
	#n = new Map();
	#r = new Set();
	#i = !0;
	#a = null;
	constructor(e, t = !0) {
		this.anchor = e, this.#i = t, this.#a = cn;
	}
	#o = (e) => {
		if (this.#e.has(e)) try {
			var t = this.#e.get(e), n = this.#t.get(t);
			if (n) lc(n), this.#r.delete(t);
			else {
				var r = this.#n.get(t);
				r && (this.#t.set(t, r.effect), this.#n.delete(t), go(fo(r.fragment)), ho(this.anchor, r.fragment), n = r.effect, n.f &= ~ie, lc(n));
			}
			this.#s(e);
			for (let [e, r] of this.#t) {
				if (e === t || this.#r.has(e)) continue;
				let i = () => {
					if (Array.from(this.#e.values()).includes(e)) {
						var t = ao();
						dc(r, t), r.f |= ie, lc(r), mo(t, _a()), this.#n.set(e, {
							effect: r,
							fragment: t
						});
					} else ic(r);
					this.#r.delete(e), this.#t.delete(e);
				};
				this.#i || !n ? (this.#r.add(e), sc(r, i, !1)) : i();
			}
		} finally {}
	};
	#s = (e) => {
		for (let t of this.#e.keys()) t !== e && t.linked || this.#e.delete(t);
		let t = Array.from(this.#e.values());
		for (let [e, n] of this.#n) t.includes(e) || (ic(n.effect), this.#n.delete(e));
	};
	ensure(e, t) {
		var n = D, r = ro();
		if (t && !this.#t.has(e) && !this.#n.has(e)) {
			if (r) {
				var i = ao(), a = _a();
				mo(i, a);
				var o = _s(() => t(a));
				o.f |= ie, n.unskip_new_effect(o), this.#n.set(e, {
					effect: o,
					fragment: i
				});
			} else this.#t.set(e, _s(() => t(this.anchor)));
		}
		if (this.#e.set(n, e), S && (this.anchor = w), r) {
			for (let [t, r] of this.#t) t === e ? n.unskip_effect(r) : n.skip_effect(r);
			for (let [t, r] of this.#n) t === e ? n.unskip_effect(r.effect) : n.skip_effect(r.effect);
			n.oncommit(this.#o), n.ondiscard(this.#s);
		} else if (this.#o(n), n !== null && n.has_skipped_branches) {
			var s = this.#t.get(e);
			s !== void 0 && n.unskip_effect(s);
		}
	}
}, ip = 0, ap = 1, op = 2;
function sp(e, t, n, r, i) {
	S && rt();
	var a = sn(), o = x, s = a ? ea(o) : ta(o, !1, !1), c = a ? ea(o) : ta(o, !1, !1);
	s.f |= oe, c.f |= oe;
	var l = new rp(e), u = {}, d = (e, t) => e === u, p = (e) => null;
	gs(() => {
		var a = L, o = D, m = t(), h = {};
		u = h;
		let g = S && f(m) === (_o(e) === "[!");
		if (g && (nt(at()), C(!1)), f(m)) {
			var _ = function() {
				var e = L, t = I, n = tn, r = D;
				return function(i = r) {
					al(e), il(t), nn(n), i !== null && !(e.f & 16384) && un(i).activate();
				};
			}(), v = !1, ee = !0;
			let e = (t) => {
				if (!(a.f & 16384 || !d(h, o))) {
					if (ee && S) queueMicrotask(() => e(t));
					else {
						v = !0;
						var n = p(o);
						if (ee) try {
							t(n === null ? ia : (e, t) => n.capture(e, t, e.equals(t)));
						} catch (e) {
							ss(e, a);
						}
						else if (n !== null) {
							var r = D;
							_(n);
							try {
								t((e, t) => n.capture(e, t, e.equals(t)));
							} catch (e) {
								ss(e, a);
							} finally {
								ln(!1), n.flush(), r?.linked && r.activate();
							}
						} else {
							_(null), D === o && o.deactivate(), ni.ensure();
							try {
								t(ia);
							} catch (e) {
								ss(e, a);
							} finally {
								ln(!1), lr || ri();
							}
						}
					}
				}
			};
			m.then((t) => {
				e((e) => {
					e(s, t), l.ensure(ap, r && ((e) => r(e, s)));
				});
			}, (t) => {
				e((e) => {
					if (e(c, t), l.ensure(op, i && ((e) => i(e, c))), !i) throw t;
				});
			}), ee = !1, S ? l.ensure(ip, n) : mt(() => {
				v || e(() => {
					l.ensure(ip, n);
				});
			});
		} else p(o) === o ? o.capture(s, m, s.equals(m)) : ia(s, m), l.ensure(ap, r && ((e) => r(e, s)));
		g && C(!0);
	}, re);
}
// node_modules/svelte/src/internal/client/dom/blocks/if.js
function U(e, t, n = !1) {
	var r;
	S && (r = w, rt());
	var i = new rp(e);
	function a(e, t) {
		if (S) {
			var n = ot(r);
			if (e !== parseInt(n.substring(1))) {
				var a = at();
				nt(a), i.anchor = a, C(!1), i.ensure(e, t), C(!0);
				return;
			}
		}
		i.ensure(e, t);
	}
	gs(() => {
		var e = !1;
		t((t, n = 0) => {
			e = !0, a(n, t);
		}), e || a(-1, null);
	}, n ? ne : 0);
}
// node_modules/svelte/src/internal/client/dom/blocks/key.js
var cp = Symbol("NaN");
function lp(e, t, n) {
	S && rt();
	var r = new rp(e), i = !sn();
	gs(() => {
		var e = t();
		e !== e && (e = cp), i && typeof e == "object" && e && (e = {}), r.ensure(e, n);
	});
}
// node_modules/clsx/dist/clsx.mjs
function up(e) {
	var t, n, r = "";
	if (typeof e == "string" || typeof e == "number") r += e;
	else if (typeof e == "object") {
		if (Array.isArray(e)) {
			var i = e.length;
			for (t = 0; t < i; t++) e[t] && (n = up(e[t])) && (r && (r += " "), r += n);
		} else for (n in e) e[n] && (r && (r += " "), r += n);
	}
	return r;
}
// node_modules/svelte/src/internal/shared/attributes.js
function dp(e) {
	return typeof e == "object" ? function() {
		for (var e, t, n = 0, r = "", i = arguments.length; n < i; n++) (e = arguments[n]) && (t = up(e)) && (r && (r += " "), r += t);
		return r;
	}(e) : e ?? "";
}
var fp = [..." 	\n\r\f\xA0\v﻿"];
function pp(e, t, n) {
	var r = e == null ? "" : "" + e;
	if (t && (r = r ? r + " " + t : t), n) {
		for (var i of Object.keys(n)) if (n[i]) r = r ? r + " " + i : i;
		else if (r.length) for (var a = i.length, o = 0; (o = r.indexOf(i, o)) >= 0;) {
			var s = o + a;
			(o === 0 || fp.includes(r[o - 1])) && (s === r.length || fp.includes(r[s])) ? r = (o === 0 ? "" : r.substring(0, o)) + r.substring(s + 1) : o = s;
		}
	}
	return r === "" ? null : r;
}
// node_modules/svelte/src/internal/client/dom/blocks/each.js
function mp(e, t) {
	return t;
}
function hp(e, t, n) {
	for (var i = [], a = t.length, o, s = 0; s < a; s++) {
		let n = t[s];
		sc(n, () => {
			if (o) {
				if (o.pending.delete(n), o.done.add(n), o.pending.size === 0) {
					var t = e.outrogroups;
					_p(e, r(o.done)), t.delete(o), t.size === 0 && (e.outrogroups = null);
				}
			} else i.push(n);
		}, !1);
	}
	if (i.length === a) {
		var c = n !== null && e.pending.size === 0;
		if (c) {
			var l = n, u = po(l);
			(function(e) {
				e.textContent = "";
			})(u), mo(u, l), e.items.clear();
		}
		_p(e, t, !c);
	} else {
		o = {
			pending: new Set(t),
			done: new Set(i)
		};
		for (let e of i) o.pending.delete(e);
		(e.outrogroups ??= new Set()).add(o);
	}
}
function gp(e) {
	var t = new Set();
	for (let n of e.pending.values()) for (let r of n) t.add(e.items.get(r).e);
	return t;
}
function _p(e, t, n = !0) {
	for (var r = e.pending.size > 0 ? gp(e) : void 0, i = 0; i < t.length; i++) {
		var a = t[i];
		r?.has(a) ? (a.f |= ie, dc(a, ao()), lc(a), a !== e.effect.last && (lm(e, a.prev, a.next), lm(e, e.effect.last, a), lm(e, a, null))) : ic(t[i], n);
	}
}
function em(e, t) {
	if (e.outrogroups !== null) {
		for (let n of e.outrogroups) if (n.pending.has(t) || n.done.has(t)) return !0;
	}
	return !1;
}
var tm = new WeakMap(), nm = {};
function rm() {
	var e = tm.get(cn ?? nm);
	if (e) return e;
	var t = _a();
	return tm.set(cn ?? nm, t), t;
}
function im(t, n, i, a, o, s = null) {
	var c = t, l = new Map();
	if (n & 4) {
		var u = t;
		c = S ? nt(eo(u)) : mo(u, _a());
	}
	S && rt();
	var d = null, f = fn(() => {
		var t = i();
		return e(t) ? t : t == null ? [] : r(t);
	}), p = new Map(), m = 0;
	function h(e) {
		if (!(v.effect.f & 16384)) {
			try {
				if (v.pending.delete(e), m === 1) return;
				var t = R(f);
				v.fallback = d, om(v, t, c, n, a), d !== null && (t.length === 0 ? d.f & 33554432 ? (d.f ^= ie, cm(d, null, c)) : lc(d) : sc(d, () => {
					d = null;
				}));
			} finally {}
			_();
		}
	}
	function g(e) {
		v.pending.delete(e), v.effect.f & 16384 || _();
	}
	function _() {
		for (var e, t = v.effect.last; t !== null;) {
			var n = t.prev;
			if (t.f & 32 && t !== d) {
				if (!(t.f & 33554432)) break;
				!(e ??= gp(v)).has(t) && !em(v, t) && ic(t);
			}
			t = n;
		}
	}
	var v = {
		effect: gs(() => {
			var e = ++m === 1, t = R(f), r = t.length;
			let u = !1;
			S && ot(c) === "[!" != (r === 0) && (c = at(), nt(c), C(!1), u = !0);
			for (var _ = new Set(), v = D, ee = ro() || !1, te = 0; te < r; te += 1) {
				S && lo(w) === 8 && _o(w) === "]" && (c = w, u = !0, C(!1));
				var y = t[te], ne = a(y, te), re = e ? null : l.get(ne);
				re ? (re.v && ia(re.v, y), re.i && ia(re.i, te), ee && v.unskip_effect(re.e)) : (re = sm(l, e ? c : rm(), y, ne, te, o, n, i), e || (re.e.f |= ie), ee && v.unskip_new_effect(re.e), l.set(ne, re)), _.add(ne);
			}
			if (r === 0 && s && !d && (e ? d = _s(() => s(c)) : (d = _s(() => s(rm())), d.f |= ie, ee && v.unskip_new_effect(d))), ee && d !== null && (r === 0 ? v.unskip_effect(d) : v.skip_effect(d)), r > _.size && function(e, t, n) {
				throw Error("https://svelte.dev/e/each_key_duplicate");
			}("", "", ""), S && r > 0 && nt(at()), !e || ee) {
				if (p.set(v, _), ee) {
					if (l.size !== _.size) for (let [e, t] of l) _.has(e) || v.skip_effect(t.e);
					v.oncommit(h), v.ondiscard(g);
				} else if (h(v), v !== null && v.has_skipped_branches) {
					for (let e of _) {
						var ae = l.get(e);
						ae !== void 0 && v.unskip_effect(ae.e);
					}
					r === 0 && d !== null && v.unskip_effect(d);
				}
			}
			u && C(!0), R(f);
		}),
		flags: n,
		items: l,
		pending: p,
		outrogroups: null,
		fallback: d
	};
	S && (c = w);
}
function am(e) {
	for (; e !== null && !(e.f & 32);) e = e.next;
	return e;
}
function om(e, t, n, i, a) {
	var o = !!(i & 8), s = t.length, c = e.items, l = am(e.effect.first), u, d = null, f, p = [], m = [], h, g, _, v;
	if (o) for (v = 0; v < s; v += 1) h = t[v], g = a(h, v), (_ = c.get(g).e).f & 33554432 || (_.nodes?.a?.measure(), (f ??= new Set()).add(_));
	for (v = 0; v < s; v += 1) {
		if (h = t[v], g = a(h, v), _ = c.get(g).e, e.outrogroups !== null) for (let t of e.outrogroups) t.pending.delete(_), t.done.delete(_);
		if (_.f & 8192 && (lc(_), o && (_.nodes?.a?.unfix(), (f ??= new Set()).delete(_))), _.f & 33554432) {
			if (_.f ^= ie, o && _.nodes?.a?.unfix(), _ === l) cm(_, null, n), lc(_);
			else {
				var ee = d ? d.next : l;
				_ === e.effect.last && (e.effect.last = _.prev), _.prev && (_.prev.next = _.next), _.next && (_.next.prev = _.prev), lm(e, d, _), lm(e, _, ee), cm(_, ee, n), lc(_), d = _, p = [], m = [], l = am(d.next);
				continue;
			}
		}
		if (_ !== l) {
			if (u !== void 0 && u.has(_)) {
				if (p.length < m.length) {
					var te = m[0], y;
					d = te.prev;
					var ne = p[0], re = p[p.length - 1];
					for (y = 0; y < p.length; y += 1) cm(p[y], te, n);
					for (y = 0; y < m.length; y += 1) u.delete(m[y]);
					lm(e, ne.prev, re.next), lm(e, d, ne), lm(e, re, te), l = te, d = re, --v, p = [], m = [];
				} else u.delete(_), cm(_, l, n), lm(e, _.prev, _.next), lm(e, _, d === null ? e.effect.first : d.next), lm(e, d, _), d = _;
				continue;
			}
			for (p = [], m = []; l !== null && l !== _;) (u ??= new Set()).add(l), m.push(l), l = am(l.next);
			if (l === null) continue;
		}
		_.f & 33554432 || p.push(_), d = _, l = am(_.next);
	}
	if (e.outrogroups !== null) {
		for (let t of e.outrogroups) t.pending.size === 0 && (_p(e, r(t.done)), e.outrogroups?.delete(t));
		e.outrogroups.size === 0 && (e.outrogroups = null);
	}
	if (l !== null || u !== void 0) {
		var ae = [];
		if (u !== void 0) for (_ of u) _.f & 8192 || ae.push(_);
		for (; l !== null;) !(l.f & 33562624) && l !== e.fallback && ae.push(l), l = am(l.next);
		var oe = ae.length;
		if (oe > 0) {
			var se = i & 4 && s === 0 ? n : null;
			if (o) {
				for (v = 0; v < oe; v += 1) {
					var b = ae[v].nodes?.a;
					b?.measure(), b?.capture_size();
				}
				for (v = 0; v < oe; v += 1) ae[v].nodes?.a?.set_position();
				for (v = 0; v < oe; v += 1) ae[v].nodes?.a?.set_transform();
			}
			hp(e, ae, se);
		}
	}
	o && mt(() => {
		if (f !== void 0) for (_ of f) _.nodes?.a?.apply();
	});
}
function sm(e, t, n, r, i, a, o, s) {
	var c = o & 1 ? o & 16 ? ea(n) : ta(n, !1, !1) : null, l = o & 2 ? ea(i) : null;
	return {
		v: c,
		i: l,
		e: _s(() => (a(t, c ?? n, l ?? i, s), () => {
			e.delete(r);
		}))
	};
}
function cm(e, t, n) {
	if (e.nodes) for (var r = e.nodes.start, i = e.nodes.end, a = t && !(t.f & 33554432) ? t.nodes.start : n; r !== null;) {
		var o = to(r);
		if (ho(a, r), r === i) return;
		r = o;
	}
}
function lm(e, t, n) {
	t === null ? e.effect.first = n : t.next = n, n === null ? e.effect.last = t : n.prev = t;
}
// node_modules/svelte/src/internal/client/dom/elements/class.js
function um(e, t, n, r, i, a) {
	var o = e[fe];
	if (S || o !== n || o === void 0) {
		var s = pp(n, r, a);
		S && s === es(e, "class") || (s == null ? ts(e, "class") : t ? e.className = s : so(e, "class", s)), e[fe] = n;
	} else if (a && i !== a) for (var c in a) {
		var l = !!a[c];
		(i == null || l !== !!i[c]) && as(e, c, l);
	}
	return a;
}
// node_modules/svelte/src/internal/client/dom/elements/bindings/select.js
function dm(e, t) {
	t ? ns(e, "selected") || so(e, "selected", "") : ts(e, "selected");
}
function fm(t, n) {
	var r = t.__defaultValue, i = t.multiple, a = i ? r ?? [] : null;
	if (!i || e(a)) {
		var o = t.selectedIndex, s = n && i ? new Set(t.selectedOptions) : null;
		for (var c of t.options) {
			var l = hm(c);
			dm(c, i ? a.includes(l) : fa(l, r));
		}
		if (n) {
			if (s !== null) for (c of t.options) {
				var u = s.has(c);
				c.selected !== u && (c.selected = u);
			}
			else t.selectedIndex !== o && (t.selectedIndex = o);
		}
	}
}
function pm(t, n, r = !1) {
	if (t.multiple) {
		if (n == null) return;
		if (!e(n)) return console.warn("https://svelte.dev/e/select_multiple_invalid_value"), void 0;
		for (var i of t.options) i.selected = n.includes(hm(i));
	} else {
		for (i of t.options) if (fa(hm(i), n)) {
			i.selected = !0;
			return;
		}
		r && n === void 0 || (t.selectedIndex = -1);
	}
}
function mm(e) {
	var t = new MutationObserver((t) => {
		t.every(gm) || ("__defaultValue" in e && fm(e, !1), "__value" in e && pm(e, e.__value));
	});
	t.observe(e, {
		childList: !0,
		subtree: !0,
		attributes: !0,
		attributeFilter: ["value"]
	}), us(() => {
		t.disconnect();
	});
}
function hm(e) {
	return "__value" in e ? e.__value : e.value;
}
function gm(e) {
	if (e.target.closest("selectedcontent") !== null) return !0;
	if (e.type === "childList") {
		var t = [...e.addedNodes, ...e.removedNodes];
		return t.length > 0 && t.every((e) => e.nodeName === "SELECTEDCONTENT");
	}
	return !1;
}
// node_modules/svelte/src/internal/client/dom/elements/attributes.js
var _m = Symbol("is custom element"), eh = Symbol("is html"), th = ge ? "link" : "LINK";
function nh(e) {
	if (S) {
		var t = !1, n = () => {
			if (!t) {
				if (t = !0, ns(e, "value")) {
					var n = e.value;
					W(e, "value", null), e.value = n;
				}
				if (ns(e, "checked")) {
					var r = e.checked;
					W(e, "checked", null), e.checked = r;
				}
			}
		};
		e[he] = n, mt(n), mc();
	}
}
function rh(e, t) {
	var n = ih(e);
	n.value === (n.value = t ?? void 0) || cn == null && typeof t == "string" && e.value === t || function(e, t) {
		e.value = t ?? "";
	}(e, t);
}
function W(e, t, n, r) {
	var i = ih(e);
	if (!(S && (i[t] = es(e, t), t === "src" || t === "srcset" || t === "href" && uo(e) === th))) {
		var a = i[t];
		a !== (i[t] = n) && (n == null ? ts(e, t) : typeof n != "string" && oh(e).has(t) ? e[t] = n : (!S || typeof n != "number" && typeof n != "boolean" || a !== String(n)) && so(e, t, n));
	}
}
function ih(e) {
	return e[de] ??= {
		[_m]: uo(e).includes("-"),
		[eh]: cn == null && e.namespaceURI === "http://www.w3.org/1999/xhtml"
	};
}
var ah = new Map();
function oh(e) {
	var t = es(e, "is"), n = t || uo(e), r = ah.get(n);
	if (r) return r;
	r = new Set(), customElements && (t || n.includes("-")) && !customElements.get(t || n.toLowerCase()) || ah.set(n, r);
	for (var i, a = e, s = Element.prototype; s !== a;) {
		for (var c in i = o(a)) i[c].set && c !== "innerHTML" && c !== "textContent" && c !== "innerText" && r.add(c);
		a = l(a);
	}
	return r;
}
// node_modules/svelte/src/internal/client/dom/elements/bindings/this.js
function sh(e, t) {
	return e === t || e?.[ce] === t;
}
function ch(e = on(), t, n, r) {
	var i = tn.r, a = L;
	return function(e) {
		return ls(4, e);
	}(() => {
		var o, s;
		return hs(() => {
			o = s, s = r?.() || [], fd(() => {
				sh(n(...s), e) || (t(e, ...s), o && sh(n(...o), e) && t(null, ...o));
			});
		}), () => {
			let r = a;
			for (; r !== i && r.parent !== null && r.parent.f & 33554432;) r = r.parent;
			let o = () => {
				s && sh(n(...s), e) && t(null, ...s);
			}, c = r.teardown;
			r.teardown = () => {
				o(), c?.();
			};
		};
	}), e;
}
// node_modules/svelte/src/internal/client/reactivity/store.js
var lh = !1;
function uh(e) {
	var t = lh;
	try {
		return lh = !1, [e(), lh];
	} finally {
		lh = t;
	}
}
// node_modules/svelte/src/internal/client/reactivity/props.js
function dh(e, t, n, r) {
	var i = !!(n & 8), o = !!(n & 16), s = r, c = !0, l = void 0, u = () => o ? (l ??= dn(r), R(l)) : (c && (c = !1, s = o ? fd(r) : r), s);
	let d;
	if (i) {
		var f = ce in e || ue in e;
		d = a(e, t)?.set ?? (f && t in e ? (n) => e[t] = n : void 0);
	}
	var p, m = !1;
	i ? [p, m] = uh(() => e[t]) : p = e[t], p === void 0 && r !== void 0 && (p = u(), d && (function(e) {
		throw Error("https://svelte.dev/e/props_invalid_value");
	}(t), d(p)));
	var h = () => {
		var n = e[t];
		return n === void 0 ? u() : (c = !0, n);
	};
	if (!(n & 4)) return h;
	if (d) {
		var g = e.$$legacy;
		return (function(e, t) {
			return arguments.length > 0 ? ((!t || g || m) && d(t ? h() : e), e) : h();
		});
	}
	var _ = (n & 1 ? dn : fn)(h);
	i && R(_);
	var v = L;
	return (function(e, t) {
		if (arguments.length > 0) {
			let n = t ? R(_) : i ? ua(e) : e;
			return j(_, n), s !== void 0 && (s = n), e;
		}
		return v.f & 16384 ? _.v : R(_);
	});
}
// node_modules/svelte/src/index-client.js
function fh(e) {
	tn === null && function(e) {
		throw Error("https://svelte.dev/e/lifecycle_outside_component");
	}("onMount"), ds(() => {
		let t = fd(e);
		if (typeof t == "function") return t;
	});
}
// node_modules/svelte/src/internal/disclose-version.js
(function() {
	if (pa === void 0) {
		pa = window;
		var e = Element.prototype, t = Node.prototype, n = Text.prototype;
		ma = a(t, "firstChild").get, ha = a(t, "nextSibling").get, u(e) && (e[fe] = void 0, e[de] = null, e[pe] = void 0, e.__e = void 0), u(n) && (n[me] = void 0);
	}
})(), typeof window < "u" && ((globalThis.__svelte ??= {}).v ??= new Set()).add("5");
// node_modules/svelte/src/reactivity/set.js
var ph = [
	"forEach",
	"isDisjointFrom",
	"isSubsetOf",
	"isSupersetOf"
], mh = [
	"difference",
	"intersection",
	"symmetricDifference",
	"union"
], hh = !1, gh = class e extends Set {
	#e = new Map();
	#t = A(0);
	#n = A(0);
	#r = ml || -1;
	constructor(e) {
		if (super(), e) {
			for (var t of e) super.add(t);
			this.#n.v = super.size;
		}
		hh || this.#a();
	}
	#i(e) {
		return ml === this.#r ? A(e) : ea(e);
	}
	#a() {
		hh = !0;
		var t = e.prototype, n = Set.prototype;
		for (let e of ph) t[e] = function(...t) {
			return R(this.#t), n[e].apply(this, t);
		};
		for (let r of mh) t[r] = function(...t) {
			R(this.#t);
			var i = n[r].apply(this, t);
			return new e(i);
		};
	}
	has(e) {
		var t = super.has(e), n = this.#e, r = n.get(e);
		if (r === void 0) {
			if (!t) return R(this.#t), !1;
			r = this.#i(!0), n.set(e, r);
		}
		return R(r), t;
	}
	add(e) {
		return na(this.#t), super.has(e) || (super.add(e), ra(this.#n, super.size), sa(this.#t)), this;
	}
	delete(e) {
		var t = this.#e, n = t.get(e);
		na(this.#t);
		var r = super.delete(e);
		return n !== void 0 && (t.delete(e), ra(n, !1)), r && (ra(this.#n, super.size), sa(this.#t)), r;
	}
	clear() {
		if (na(this.#t), super.size !== 0) {
			super.clear();
			var e = this.#e;
			for (var t of e.values()) ra(t, !1);
			e.clear(), ra(this.#n, 0), sa(this.#t);
		}
	}
	keys() {
		return this.values();
	}
	values() {
		return R(this.#t), super.values();
	}
	entries() {
		return R(this.#t), super.entries();
	}
	[Symbol.iterator]() {
		return this.keys();
	}
	get size() {
		return R(this.#n);
	}
}, _h = {
	panel: "M3 5h18v14H3z M9 5v14",
	copy: "M9 9h12v12H9z M15 6V3H3v12h3",
	search: "M20.5 20.5 16 16 M18 10.5a7.5 7.5 0 1 1-15 0 7.5 7.5 0 1 1 15 0Z",
	stack: "m12 3 10 5-10 5L2 8Z M2 12l10 5 10-5 M2 16l10 5 10-5",
	folder: "M3 6a2 2 0 0 1 2-2h5l2 3h7a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z M3 10h18",
	file: "M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z M14 2v6h6 M8 12h8 M8 16h6",
	refresh: "M20 5v5h-5 M20 10a8 8 0 1 0-1 6",
	right: "m9 6 6 6-6 6",
	close: "m6 6 12 12 M6 18 18 6",
	download: "M12 3v12m-5-5 5 5 5-5 M4 15v4a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-4"
}, eg = function(e, t) {
	return mf(e, t, "svg");
}("<svg viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\"><path></path></svg>");
function G(e, t) {
	let n = dh(t, "size", 3, 18);
	var r = eg(), i = N(r);
	F(() => {
		W(r, "width", n()), W(r, "height", n()), W(i, "d", _h[t.name]);
	}), V(e, r);
}
// Branch.svelte
var tg = B("<div><button class=\"expand\"><!></button> <button><!><span> </span></button></div> <!>", 1), ng = B("<button class=\"tree-file\"><!><span> </span></button>"), rg = B("<li><!></li>"), ig = B("<li class=\"tree-note\">Empty folder</li>"), ag = B("<li><button class=\"tree-note\"> </button></li>"), og = B("<ul class=\"branch\"><!> <!></ul>"), sg = B("<small class=\"tree-note\" role=\"alert\"> </small>"), cg = B("<small class=\"tree-note\" role=\"status\">Loading…</small>");
function lg(e, t) {
	rn(t, !0);
	let n = A(100);
	var r = gf();
	sp(no(r), () => t.directory(t.space, t.path), (e) => {
		V(e, cg());
	}, (e, r) => {
		var i = og(), a = M(i);
		im(a, 17, () => R(r).slice(0, R(n)), (e) => e.is_dir + e.path, (e, n) => {
			let r = E(() => R(n).path.split("/").at(-1));
			var i = rg(), a = M(i), o = (e) => {
				let i = E(() => t.expanded.has(JSON.stringify([t.space.name, R(n).path])));
				var a = tg(), o = no(a);
				let s;
				var c = M(o);
				G(M(c), {
					name: "right",
					size: 14
				}), T(c);
				var l = P(c, 2), u = M(l);
				G(u, {
					name: "folder",
					size: 16
				});
				var d = N(P(u), !0);
				T(l), T(o);
				var f = P(o, 2), p = (e) => {
					lg(e, {
						get space() {
							return t.space;
						},
						get path() {
							return R(n).path;
						},
						get directory() {
							return t.directory;
						},
						get expanded() {
							return t.expanded;
						},
						get toggle() {
							return t.toggle;
						},
						get current() {
							return t.current;
						},
						get visit() {
							return t.visit;
						},
						get open() {
							return t.open;
						}
					});
				};
				U(f, (e) => {
					R(i) && e(p);
				}), F(() => {
					s = um(o, 1, "tree-row", null, s, { chosen: t.current === R(n).path }), W(c, "aria-label", "Toggle " + R(n).path), W(c, "aria-expanded", R(i)), W(l, "title", R(n).path), W(l, "aria-current", t.current === R(n).path ? "page" : void 0), H(d, R(r));
				}), z("click", c, () => t.toggle(t.space.name, R(n).path)), z("click", l, () => t.visit(t.space.name, !0, R(n).path)), V(e, a);
			}, s = (e) => {
				var i = ng(), a = M(i);
				G(a, {
					name: "file",
					size: 15
				});
				var o = N(P(a), !0);
				T(i), F(() => {
					W(i, "title", R(n).path), H(o, R(r));
				}), z("click", i, () => t.open(t.space.name, R(n))), V(e, i);
			};
			U(a, (e) => {
				R(n).is_dir ? e(o) : e(s, -1);
			}), T(i), V(e, i);
		}, (e) => {
			V(e, ig());
		});
		var o = P(a, 2), s = (e) => {
			var t = ag(), i = M(t), a = N(i);
			T(t), F(() => H(a, `Show more (${R(r).length - R(n)})`)), z("click", i, () => j(n, R(n) + 100)), V(e, t);
		};
		U(o, (e) => {
			R(r).length > R(n) && e(s);
		}), T(i), V(e, i);
	}, (e, t) => {
		var n = sg(), r = N(n, !0);
		F(() => H(r, R(t).message)), V(e, n);
	}), V(e, r), an();
}
af(["click"]);
// ../assets/icon-gradient.svg?no-inline
var ug = "/web/app.svg", { readerContext: dg, instance: fg } = JSON.parse(document.getElementById("settings").textContent);
async function pg(e, t) {
	let n = new Headers(t.headers);
	n.set("X-Service-Instance", fg), dg && n.set("X-Reader-Context", dg);
	let r = await fetch(e, {
		...t,
		headers: n
	});
	if (r.status === 409 || dg && (r.status === 401 || e === "/health" && r.status === 403)) throw window.dispatchEvent(new Event("accesschanged")), Error("Access changed. Reopen the reader.");
	if (!r.ok) {
		let e = await r.json().catch(() => null), t = Error(e?.error || "Request failed (" + r.status + ")");
		throw t.status = r.status, t;
	}
	return r;
}
async function mg(e, t, n) {
	let r = {
		signal: t,
		cache: "no-store"
	};
	n && (r.method = "POST", r.headers = { "Content-Type": "application/json" }, r.body = JSON.stringify(n));
	let i = await pg(e, r), a = await i.json(), o = i.headers.get("X-Search-Stats");
	return o ? {
		hits: a,
		stats: JSON.parse(o)
	} : a;
}
function hg(e, { space: t, path: n }) {
	return e + "?" + new URLSearchParams({
		space: t,
		path: n
	});
}
function gg(e, t, n, r) {
	return mg("/api/index/files?" + new URLSearchParams({
		space: e,
		offset: t,
		limit: n
	}), r);
}
function _g(e, t) {
	let n = new Map();
	return (r, i) => {
		let a = JSON.stringify([r.name, i]);
		if (!n.has(a)) {
			let o = mg(hg(e, {
				space: r.name,
				path: i
			}), t).then((e) => e.sort((e, t) => Number(t.is_dir) - Number(e.is_dir)));
			n.set(a, o), o.catch(() => n.delete(a));
		}
		return n.get(a);
	};
}
// Pipeline.svelte
var e_ = B("<small> </small>"), t_ = B("<progress></progress> <small> </small>", 1), n_ = B("<li><strong> </strong> <!></li>"), r_ = B("<details class=\"pipeline\"><summary><!><strong>Pipeline</strong> <span> </span> <span class=\"timing\"> </span></summary> <ol></ol> <p><!>Core time excludes queue and network. Rank files counts this page.</p></details>");
function i_(e, t) {
	rn(t, !0);
	let n = {
		keyword: "Lexical",
		similarity: "Semantic",
		hybrid: "Hybrid"
	}, r = (e, t) => e.toLocaleString() + " " + t + (e === 1 ? "" : "s"), i = {
		prepare: "Prepare",
		lexical: "Lexical",
		semantic: "Semantic",
		rerank: "Rerank",
		files: "Rank files"
	}, a = (e) => e < 1 ? Math.round(e * 1e3) + " µs" : e.toLocaleString(void 0, { maximumFractionDigits: 1 }) + " ms";
	var o = r_(), s = M(o), c = M(s);
	G(c, {
		name: "right",
		size: 15
	});
	var l = P(c, 3), u = N(l), d = N(P(l, 2), !0);
	T(s);
	var f = P(s, 2);
	im(f, 21, () => Object.entries(i), mp, (e, n) => {
		var i = E(() => m(R(n), 2));
		let o = () => R(i)[0], s = () => R(i)[1], c = E(() => t.stats[o()]);
		var l = n_();
		let u;
		var d = M(l), f = N(d, !0), p = P(d, 2), h = (e) => {
			var t = e_(), n = N(t);
			F(() => H(n, `Skipped · ${R(c).reason ?? ""}`)), V(e, t);
		}, g = (e) => {
			var n = t_(), i = no(n), l = N(P(i, 2));
			F((e, n) => {
				W(i, "aria-label", s() + " share of search time"), W(i, "max", t.stats.elapsed_ms || 1), rh(i, R(c).elapsed_ms), H(l, `${e ?? ""} · ${n ?? ""}`);
			}, [() => a(R(c).elapsed_ms), () => r(R(c).count, o() === "files" ? "file" : "chunk")]), V(e, n);
		};
		U(p, (e) => {
			R(c).reason ? e(h) : e(g, -1);
		}), T(l), F(() => {
			u = um(l, 1, "", null, u, { skipped: !!R(c).reason }), H(f, s());
		}), V(e, l);
	}), T(f);
	var p = P(f, 2), h = M(p), g = (e) => {
		var n = hf();
		F(() => H(n, `Model · ${t.stats.embedding_model ?? ""}.`)), V(e, n);
	};
	U(h, (e) => {
		t.stats.embedding_model && e(g);
	}), it(), T(p), T(o), F((e) => {
		H(u, `${t.mode ? "" : "Full · "}${n[t.stats.mode] ?? ""}`), H(d, e);
	}, [() => a(t.stats.elapsed_ms)]), V(e, o), an();
}
// Match.svelte
var a_ = B("<mark> </mark>");
function o_(e, t) {
	rn(t, !0);
	let n = E(() => {
		if (!t.query || t.query.length > t.text.length) return [t.text];
		let e = t.query.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
		return t.text.split(RegExp("(" + e + ")", "iu"));
	});
	var r = gf();
	im(no(r), 17, () => R(n), mp, (e, t, n) => {
		var r = gf(), i = no(r), a = (e) => {
			var n = a_(), r = N(n, !0);
			F(() => H(r, R(t))), V(e, n);
		}, o = (e) => {
			var n = hf();
			F(() => H(n, R(t))), V(e, n);
		};
		U(i, (e) => {
			n % 2 ? e(a) : e(o, -1);
		}), V(e, r);
	}), V(e, r), an();
}
// node_modules/acorn/dist/acorn.mjs
var s_ = [
	509,
	0,
	227,
	0,
	150,
	4,
	294,
	9,
	1368,
	2,
	2,
	1,
	6,
	3,
	41,
	2,
	5,
	0,
	166,
	1,
	574,
	3,
	9,
	9,
	7,
	9,
	32,
	4,
	318,
	1,
	31,
	4,
	33,
	15,
	71,
	10,
	50,
	3,
	123,
	2,
	54,
	14,
	32,
	10,
	3,
	1,
	11,
	3,
	46,
	10,
	8,
	0,
	46,
	9,
	7,
	2,
	37,
	13,
	2,
	9,
	6,
	1,
	45,
	0,
	13,
	2,
	49,
	13,
	9,
	3,
	2,
	11,
	83,
	11,
	7,
	0,
	3,
	0,
	158,
	11,
	6,
	9,
	7,
	3,
	56,
	1,
	2,
	6,
	3,
	1,
	3,
	2,
	10,
	0,
	11,
	1,
	3,
	6,
	4,
	4,
	68,
	8,
	2,
	0,
	3,
	0,
	2,
	3,
	2,
	4,
	2,
	0,
	15,
	1,
	83,
	17,
	10,
	9,
	5,
	0,
	82,
	19,
	13,
	9,
	214,
	6,
	3,
	8,
	28,
	1,
	83,
	16,
	16,
	9,
	82,
	12,
	9,
	9,
	7,
	19,
	58,
	14,
	5,
	9,
	243,
	14,
	166,
	9,
	71,
	5,
	2,
	1,
	3,
	3,
	2,
	0,
	2,
	1,
	13,
	9,
	120,
	6,
	3,
	6,
	4,
	0,
	29,
	9,
	41,
	6,
	2,
	3,
	9,
	0,
	10,
	10,
	47,
	15,
	199,
	7,
	137,
	9,
	54,
	7,
	2,
	7,
	17,
	9,
	57,
	21,
	2,
	13,
	123,
	5,
	4,
	0,
	2,
	1,
	2,
	6,
	2,
	0,
	9,
	9,
	49,
	4,
	2,
	1,
	2,
	4,
	9,
	9,
	55,
	9,
	7,
	0,
	259,
	3,
	10,
	1,
	2,
	0,
	49,
	6,
	4,
	4,
	14,
	10,
	5350,
	0,
	7,
	14,
	11465,
	27,
	2343,
	9,
	87,
	9,
	39,
	4,
	60,
	6,
	26,
	9,
	535,
	9,
	470,
	0,
	2,
	54,
	8,
	3,
	82,
	0,
	12,
	1,
	19628,
	1,
	4178,
	9,
	519,
	45,
	3,
	22,
	481,
	1,
	61,
	4,
	4,
	5,
	9,
	7,
	3,
	6,
	31,
	3,
	149,
	2,
	12,
	2,
	9,
	1,
	3,
	0,
	33,
	1,
	1357,
	49,
	513,
	54,
	5,
	49,
	9,
	0,
	15,
	0,
	23,
	4,
	2,
	14,
	1361,
	6,
	2,
	16,
	3,
	6,
	2,
	1,
	2,
	4,
	101,
	0,
	161,
	6,
	10,
	9,
	357,
	0,
	62,
	13,
	499,
	13,
	245,
	1,
	2,
	9,
	233,
	0,
	3,
	0,
	8,
	1,
	6,
	0,
	475,
	6,
	110,
	6,
	6,
	9,
	4759,
	9,
	787719,
	239
], c_ = [
	0,
	11,
	2,
	25,
	2,
	18,
	2,
	1,
	2,
	14,
	3,
	13,
	35,
	122,
	70,
	52,
	268,
	28,
	4,
	48,
	48,
	31,
	14,
	29,
	6,
	37,
	11,
	29,
	3,
	35,
	5,
	7,
	2,
	4,
	43,
	157,
	19,
	35,
	5,
	35,
	5,
	39,
	9,
	51,
	13,
	10,
	2,
	14,
	2,
	6,
	2,
	1,
	2,
	10,
	2,
	14,
	2,
	6,
	2,
	1,
	4,
	51,
	13,
	310,
	10,
	21,
	11,
	7,
	25,
	5,
	2,
	41,
	2,
	13,
	65,
	5,
	3,
	0,
	2,
	43,
	2,
	1,
	4,
	0,
	3,
	22,
	11,
	22,
	10,
	30,
	66,
	18,
	2,
	1,
	11,
	21,
	11,
	25,
	7,
	25,
	39,
	55,
	7,
	1,
	65,
	0,
	16,
	3,
	2,
	2,
	2,
	28,
	43,
	28,
	4,
	28,
	36,
	7,
	2,
	27,
	28,
	53,
	11,
	21,
	11,
	18,
	14,
	17,
	111,
	72,
	56,
	50,
	14,
	50,
	14,
	35,
	39,
	27,
	10,
	22,
	251,
	41,
	7,
	1,
	17,
	5,
	18,
	21,
	18,
	28,
	11,
	0,
	9,
	21,
	43,
	17,
	47,
	20,
	28,
	22,
	13,
	52,
	58,
	1,
	3,
	0,
	14,
	44,
	33,
	24,
	27,
	35,
	30,
	0,
	3,
	0,
	9,
	34,
	4,
	0,
	13,
	47,
	15,
	3,
	22,
	0,
	2,
	0,
	36,
	17,
	2,
	24,
	20,
	1,
	64,
	6,
	2,
	0,
	2,
	3,
	2,
	14,
	2,
	9,
	8,
	46,
	39,
	7,
	3,
	1,
	3,
	21,
	2,
	6,
	2,
	1,
	2,
	4,
	4,
	0,
	19,
	0,
	13,
	4,
	31,
	9,
	2,
	0,
	3,
	0,
	2,
	37,
	2,
	0,
	26,
	0,
	2,
	0,
	45,
	52,
	19,
	3,
	21,
	2,
	31,
	47,
	21,
	1,
	2,
	0,
	185,
	46,
	42,
	3,
	37,
	47,
	21,
	0,
	60,
	42,
	14,
	0,
	72,
	26,
	38,
	6,
	186,
	43,
	117,
	63,
	32,
	7,
	3,
	0,
	3,
	7,
	2,
	1,
	2,
	23,
	16,
	0,
	2,
	0,
	95,
	7,
	3,
	38,
	17,
	0,
	2,
	0,
	29,
	0,
	11,
	39,
	8,
	0,
	22,
	0,
	12,
	45,
	20,
	0,
	19,
	72,
	18,
	0,
	182,
	32,
	32,
	8,
	2,
	36,
	18,
	0,
	50,
	29,
	113,
	6,
	2,
	1,
	2,
	37,
	22,
	0,
	26,
	5,
	2,
	1,
	2,
	31,
	15,
	0,
	24,
	43,
	22,
	0,
	239,
	18,
	16,
	0,
	2,
	12,
	2,
	33,
	125,
	0,
	80,
	921,
	103,
	111,
	6,
	206,
	13,
	310,
	2314,
	96,
	16,
	1071,
	18,
	5,
	26,
	3994,
	6,
	582,
	6842,
	29,
	1763,
	568,
	8,
	30,
	18,
	78,
	18,
	29,
	19,
	47,
	17,
	3,
	32,
	20,
	6,
	18,
	433,
	44,
	212,
	63,
	33,
	24,
	3,
	24,
	45,
	74,
	6,
	0,
	67,
	12,
	65,
	1,
	2,
	0,
	15,
	4,
	10,
	7386,
	37,
	33,
	96,
	114,
	14,
	913,
	15,
	50,
	7710,
	3,
	2,
	6,
	2,
	1,
	2,
	296,
	10,
	0,
	30,
	2,
	3,
	0,
	15,
	4,
	8,
	395,
	2309,
	106,
	6,
	12,
	4,
	8,
	8,
	9,
	5991,
	84,
	2,
	70,
	2,
	1,
	3,
	0,
	3,
	1,
	3,
	3,
	2,
	11,
	2,
	0,
	2,
	6,
	2,
	64,
	2,
	3,
	3,
	7,
	2,
	6,
	2,
	27,
	2,
	3,
	2,
	4,
	2,
	0,
	4,
	6,
	2,
	340,
	2,
	24,
	2,
	24,
	2,
	30,
	2,
	24,
	2,
	30,
	2,
	24,
	2,
	30,
	2,
	24,
	2,
	30,
	2,
	24,
	2,
	7,
	1845,
	129,
	15,
	6,
	55,
	50,
	49,
	61,
	147,
	44,
	11,
	6,
	17,
	0,
	322,
	29,
	19,
	43,
	485,
	27,
	229,
	29,
	3,
	0,
	208,
	30,
	2,
	2,
	2,
	1,
	2,
	6,
	3,
	4,
	10,
	1,
	225,
	6,
	2,
	3,
	2,
	1,
	2,
	14,
	2,
	196,
	60,
	67,
	8,
	0,
	1205,
	3,
	2,
	26,
	2,
	1,
	2,
	0,
	3,
	0,
	2,
	9,
	2,
	3,
	2,
	0,
	2,
	0,
	7,
	0,
	5,
	0,
	2,
	0,
	2,
	0,
	2,
	2,
	2,
	1,
	2,
	0,
	3,
	0,
	2,
	0,
	2,
	0,
	2,
	0,
	2,
	0,
	2,
	1,
	2,
	0,
	3,
	3,
	2,
	6,
	2,
	3,
	2,
	3,
	2,
	0,
	2,
	9,
	2,
	16,
	6,
	2,
	2,
	4,
	2,
	16,
	4421,
	42719,
	33,
	4382,
	2,
	5773,
	3,
	7472,
	16,
	621,
	2467,
	541,
	1507,
	4938,
	6,
	8489,
	39815,
	11327
], l_ = "ªµºÀ-ÖØ-öø-ˁˆ-ˑˠ-ˤˬˮͰ-ʹͶͷͺ-ͽͿΆΈ-ΊΌΎ-ΡΣ-ϵϷ-ҁҊ-ԯԱ-Ֆ՘ՙՠ-ֈ֋֌א-תׯ-ײؠ-يٮٯٱ-ۓەۥۦۮۯۺ-ۼۿܐܒ-ܯݍ-ޥޱߊ-ߪߴߵߺࠀ-ࠕࠚࠤࠨࡀ-ࡘࡠ-ࡪࡰ-ࢇࢉ-࢏ࢠ-ࣉऄ-हऽॐक़-ॡॱ-ঀঅ-ঌএঐও-নপ-রলশ-হঽৎড়ঢ়য়-ৡৰৱৼਅ-ਊਏਐਓ-ਨਪ-ਰਲਲ਼ਵਸ਼ਸਹਖ਼-ੜਫ਼ੲ-ੴઅ-ઍએ-ઑઓ-નપ-રલળવ-હઽૐૠૡૹଅ-ଌଏଐଓ-ନପ-ରଲଳଵ-ହଽଡ଼ଢ଼ୟ-ୡୱஃஅ-ஊஎ-ஐஒ-கஙசஜஞடணதந-பம-ஹௐఅ-ఌఎ-ఐఒ-నప-హఽౘ-ౚ౜ౝౠౡಀಅ-ಌಎ-ಐಒ-ನಪ-ಳವ-ಹಽ೜-ೞೠೡೱೲഄ-ഌഎ-ഐഒ-ഺഽൎൔ-ൖൟ-ൡൺ-ൿඅ-ඖක-නඳ-රලව-ෆก-ะาำเ-ๆກຂຄຆ-ຊຌ-ຣລວ-ະາຳຽເ-ໄໆໜ-ໟༀཀ-ཇཉ-ཬྈ-ྌက-ဪဿၐ-ၕၚ-ၝၡၥၦၮ-ၰၵ-ႁႎႠ-ჅჇჍა-ჺჼ-ቈቊ-ቍቐ-ቖቘቚ-ቝበ-ኈኊ-ኍነ-ኰኲ-ኵኸ-ኾዀዂ-ዅወ-ዖዘ-ጐጒ-ጕጘ-ፚᎀ-ᎏᎠ-Ᏽᏸ-ᏽᐁ-ᙬᙯ-ᙿᚁ-ᚚᚠ-ᛪᛮ-ᛸᜀ-ᜑᜟ-ᜱᝀ-ᝑᝠ-ᝬᝮ-ᝰក-ឳៗៜᠠ-ᡸᢀ-ᢨᢪᢰ-ᣵᤀ-ᤞᥐ-ᥭᥰ-ᥴᦀ-ᦫᦰ-ᧉᨀ-ᨖᨠ-ᩔᪧᬅ-ᬳᭅ-ᭌᮃ-ᮠᮮᮯᮺ-ᯥᰀ-ᰣᱍ-ᱏᱚ-ᱽᲀ-ᲊᲐ-ᲺᲽ-Ჿᳩ-ᳬᳮ-ᳳᳵᳶᳺᴀ-ᶿḀ-ἕἘ-Ἕἠ-ὅὈ-Ὅὐ-ὗὙὛὝὟ-ώᾀ-ᾴᾶ-ᾼιῂ-ῄῆ-ῌῐ-ΐῖ-Ίῠ-Ῥῲ-ῴῶ-ῼⁱⁿ₏-₟ℂℇℊ-ℓℕ℘-ℝℤΩℨK-ℹℼ-ℿⅅ-ⅉⅎⅠ-ↈⰀ-ⳤⳫ-ⳮⳲⳳⴀ-ⴥⴧⴭⴰ-ⵧⵯⶀ-ⶖⶠ-ⶦⶨ-ⶮⶰ-ⶶⶸ-ⶾⷀ-ⷆⷈ-ⷎⷐ-ⷖⷘ-ⷞ々-〇〡-〩〱-〵〸-〼ぁ-ゖ゛-ゟァ-ヺー-ヿㄅ-ㄯㄱ-ㆎㆠ-ㆿㇰ-ㇿ㐀-䶿一-ꒌꓐ-ꓽꔀ-ꘌꘐ-ꘟꘪꘫꙀ-ꙮꙿ-ꚝꚠ-ꛯꜗ-ꜟꜢ-ꞈꞋ-꟝꟢꟱-ꠁꠃ-ꠅꠇ-ꠊꠌ-ꠢꡀ-ꡳꢂ-ꢳꣲ-ꣷꣻꣽꣾꤊ-ꤥꤰ-ꥆꥠ-ꥼꦄ-ꦲꧏꧠ-ꧤꧦ-ꧯꧺ-ꧾꨀ-ꨨꩀ-ꩂꩄ-ꩋꩠ-ꩶꩺꩾ-ꪯꪱꪵꪶꪹ-ꪽꫀꫂꫛ-ꫝꫠ-ꫪꫲ-ꫴꬁ-ꬆꬉ-ꬎꬑ-ꬖꬠ-ꬦꬨ-ꬮꬰ-ꭚꭜ-ꭩ꭬꭭ꭰ-ꯢ가-힣ힰ-ퟆퟋ-ퟻ豈-舘並-龎ﬀ-ﬆﬓ-ﬗיִײַ-ﬨשׁ-זּטּ-לּמּנּסּףּפּצּ-ﮱﯓ-ﴽﵐ-ﶏﶒ-ﷇﷰ-ﷻﹰ-ﹴﹶ-ﻼＡ-Ｚａ-ｚｦ-ﾾￂ-ￇￊ-ￏￒ-ￗￚ-ￜ", u_ = {
	3: "abstract boolean byte char class double enum export extends final float goto implements import int interface long native package private protected public short static super synchronized throws transient volatile",
	5: "class enum extends super const export import",
	6: "enum",
	strict: "implements interface let package private protected public static yield",
	strictBind: "eval arguments"
}, d_ = "break case catch continue debugger default do else finally for function if return switch throw try var while with null true false instanceof typeof void delete new in this", f_ = {
	5: d_,
	"5module": d_ + " export import",
	6: d_ + " const class extends export import super"
}, p_ = /^in(stanceof)?$/, m_ = RegExp("[" + l_ + "]"), h_ = RegExp("[" + l_ + "‌‍·̀-ͯ·҃-֑҇-ׇֽֿׁׂׅׄ-׉ؐ-ًؚ-٩ٰۖ-ۜ۟-۪ۤۧۨ-ۭ۰-۹ܑܰ-݊ަ-ް߀-߉߫-߽߳ࠖ-࠙ࠛ-ࠣࠥ-ࠧࠩ-࡙࠭-࡛ࢗ-࢟࣊-ࣣ࣡-ःऺ-़ा-ॏ॑-ॗॢॣ०-९ঁ-ঃ়া-ৄেৈো-্ৗৢৣ০-৯৾ਁ-ਃ਼ਾ-ੂੇੈੋ-੍ੑ੦-ੱੵઁ-ઃ઼ા-ૅે-ૉો-્ૢૣ૦-૯ૺ-૿ଁ-ଃ଼ା-ୄେୈୋ-୍୓-ୗୢୣ୦-୯ஂா-ூெ-ைொ-்ௗ௦-௯ఀ-ఄ఼ా-ౄె-ైొ-్ౕౖౢౣ౦-౯ಁ-ಃ಼ಾ-ೄೆ-ೈೊ-್ೕೖೢೣ೦-೯ೳഀ-ഃ഻഼ാ-ൄെ-ൈൊ-്ൗൢൣ൦-൯ඁ-ඃ්ා-ුූෘ-ෟ෦-෯ෲෳัิ-ฺ็-๎๐-๙ັິ-ຼ່-໎໐-໙༘༙༠-༩༹༵༷༾༿ཱ-྄྆྇ྍ-ྗྙ-ྼ࿆ါ-ှ၀-၉ၖ-ၙၞ-ၠၢ-ၤၧ-ၭၱ-ၴႂ-ႍႏ-ႝ፝-፟፩-፱ᜒ-᜕ᜲ-᜴ᝒᝓᝲᝳ឴-៓៝០-៩᠋-᠍᠏-᠙ᢩᤠ-ᤫᤰ-᤻᥆-᥏᧐-᧚ᨗ-ᨛᩕ-ᩞ᩠-᩿᩼-᪉᪐-᪙᪰-᪽ᪿ-᫰ᬀ-ᬄ᬴-᭄᭐-᭙᭫-᭳ᮀ-ᮂᮡ-ᮭ᮰-᮹᯦-᯳ᰤ-᰷᱀-᱉᱐-᱙᳐-᳔᳒-᳨᳭᳴᳷-᳹᷀-᷿‌‍‿⁀⁔⃐-⃥⃜⃡-⃰⳯-⵿⳱ⷠ-〪ⷿ-゙゚〯・꘠-꘩꙯ꙴ-꙽ꚞꚟ꛰꛱ꠂ꠆ꠋꠣ-ꠧ꠬ꢀꢁꢴ-ꣅ꣐-꣙꣠-꣱ꣿ-꤉ꤦ-꤭ꥇ-꥓ꦀ-ꦃ꦳-꧀꧐-꧙ꧥ꧰-꧹ꨩ-ꨶꩃꩌꩍ꩐-꩙ꩻ-ꩽꪰꪲ-ꪴꪷꪸꪾ꪿꫁ꫫ-ꫯꫵ꫶ꯣ-ꯪ꯬꯭꯰-꯹ﬞ︀-️︠-︯︳︴﹍-﹏０-９＿･]");
function g_(e, t) {
	for (var n = 65536, r = 0; r < t.length; r += 2) {
		if ((n += t[r]) > e) return !1;
		if ((n += t[r + 1]) >= e) return !0;
	}
	return !1;
}
function __(e, t) {
	return e < 65 ? e === 36 : e < 91 ? !0 : e < 97 ? e === 95 : e < 123 ? !0 : e <= 65535 ? e >= 170 && m_.test(String.fromCharCode(e)) : t !== !1 && g_(e, c_);
}
function e1(e, t) {
	return e < 48 ? e === 36 : e < 58 ? !0 : e < 65 ? !1 : e < 91 ? !0 : e < 97 ? e === 95 : e < 123 ? !0 : e <= 65535 ? e >= 170 && h_.test(String.fromCharCode(e)) : t === !1 ? !1 : g_(e, c_) || g_(e, s_);
}
var K = function(e, t) {
	t === void 0 && (t = {}), this.label = e, this.keyword = t.keyword, this.beforeExpr = !!t.beforeExpr, this.startsExpr = !!t.startsExpr, this.isLoop = !!t.isLoop, this.isAssign = !!t.isAssign, this.prefix = !!t.prefix, this.postfix = !!t.postfix, this.binop = t.binop || null, this.updateContext = null;
};
function t1(e, t) {
	return new K(e, {
		beforeExpr: !0,
		binop: t
	});
}
var n1 = { beforeExpr: !0 }, r1 = { startsExpr: !0 }, i1 = {};
function q(e, t) {
	return t === void 0 && (t = {}), t.keyword = e, i1[e] = new K(e, t);
}
var J = {
	num: new K("num", r1),
	regexp: new K("regexp", r1),
	string: new K("string", r1),
	name: new K("name", r1),
	privateId: new K("privateId", r1),
	eof: new K("eof"),
	bracketL: new K("[", {
		beforeExpr: !0,
		startsExpr: !0
	}),
	bracketR: new K("]"),
	braceL: new K("{", {
		beforeExpr: !0,
		startsExpr: !0
	}),
	braceR: new K("}"),
	parenL: new K("(", {
		beforeExpr: !0,
		startsExpr: !0
	}),
	parenR: new K(")"),
	comma: new K(",", n1),
	semi: new K(";", n1),
	colon: new K(":", n1),
	dot: new K("."),
	question: new K("?", n1),
	questionDot: new K("?."),
	arrow: new K("=>", n1),
	template: new K("template"),
	invalidTemplate: new K("invalidTemplate"),
	ellipsis: new K("...", n1),
	backQuote: new K("`", r1),
	dollarBraceL: new K("${", {
		beforeExpr: !0,
		startsExpr: !0
	}),
	eq: new K("=", {
		beforeExpr: !0,
		isAssign: !0
	}),
	assign: new K("_=", {
		beforeExpr: !0,
		isAssign: !0
	}),
	incDec: new K("++/--", {
		prefix: !0,
		postfix: !0,
		startsExpr: !0
	}),
	prefix: new K("!/~", {
		beforeExpr: !0,
		prefix: !0,
		startsExpr: !0
	}),
	logicalOR: t1("||", 1),
	logicalAND: t1("&&", 2),
	bitwiseOR: t1("|", 3),
	bitwiseXOR: t1("^", 4),
	bitwiseAND: t1("&", 5),
	equality: t1("==/!=/===/!==", 6),
	relational: t1("</>/<=/>=", 7),
	bitShift: t1("<</>>/>>>", 8),
	plusMin: new K("+/-", {
		beforeExpr: !0,
		binop: 9,
		prefix: !0,
		startsExpr: !0
	}),
	modulo: t1("%", 10),
	star: t1("*", 10),
	slash: t1("/", 10),
	starstar: new K("**", { beforeExpr: !0 }),
	coalesce: t1("??", 1),
	_break: q("break"),
	_case: q("case", n1),
	_catch: q("catch"),
	_continue: q("continue"),
	_debugger: q("debugger"),
	_default: q("default", n1),
	_do: q("do", {
		isLoop: !0,
		beforeExpr: !0
	}),
	_else: q("else", n1),
	_finally: q("finally"),
	_for: q("for", { isLoop: !0 }),
	_function: q("function", r1),
	_if: q("if"),
	_return: q("return", n1),
	_switch: q("switch"),
	_throw: q("throw", n1),
	_try: q("try"),
	_var: q("var"),
	_const: q("const"),
	_while: q("while", { isLoop: !0 }),
	_with: q("with"),
	_new: q("new", {
		beforeExpr: !0,
		startsExpr: !0
	}),
	_this: q("this", r1),
	_super: q("super", r1),
	_class: q("class", r1),
	_extends: q("extends", n1),
	_export: q("export"),
	_import: q("import", r1),
	_null: q("null", r1),
	_true: q("true", r1),
	_false: q("false", r1),
	_in: q("in", {
		beforeExpr: !0,
		binop: 7
	}),
	_instanceof: q("instanceof", {
		beforeExpr: !0,
		binop: 7
	}),
	_typeof: q("typeof", {
		beforeExpr: !0,
		prefix: !0,
		startsExpr: !0
	}),
	_void: q("void", {
		beforeExpr: !0,
		prefix: !0,
		startsExpr: !0
	}),
	_delete: q("delete", {
		beforeExpr: !0,
		prefix: !0,
		startsExpr: !0
	})
}, a1 = typeof Map == "function" ? new Map(Object.entries(i1)) : null, o1 = a1 ? function(e) {
	return a1.get(e);
} : function(e) {
	return i1[e];
}, s1 = /\r\n?|\n|\u2028|\u2029/, c1 = new RegExp(s1.source, "g");
function l1(e) {
	return e === 10 || e === 13 || e === 8232 || e === 8233;
}
function u1(e, t, n) {
	n === void 0 && (n = e.length);
	for (var r = t; r < n; r++) {
		var i = e.charCodeAt(r);
		if (l1(i)) return r < n - 1 && i === 13 && e.charCodeAt(r + 1) === 10 ? r + 2 : r + 1;
	}
	return -1;
}
var d1 = /[\u1680\u2000-\u200a\u202f\u205f\u3000\ufeff]/, f1 = /(?:[\n\r\u2028\u2029]\s*(:?-->.*)?|\s|\/\/.*|<!--.*|\/\*[^]*?\*\/)*/g, p1 = /(?:\s|\/\/.*|\/\*[^]*?\*\/)*/g;
function m1(e) {
	return e ? p1 : f1;
}
var h1 = Object.prototype, g1 = h1.hasOwnProperty, _1 = h1.toString, e0 = Object.hasOwn || (function(e, t) {
	return g1.call(e, t);
}), t0 = Array.isArray || (function(e) {
	return _1.call(e) === "[object Array]";
}), n0 = Object.create(null);
function r0(e) {
	return n0[e] || (n0[e] = RegExp("^(?:" + e.replace(/ /g, "|") + ")$"));
}
function i0(e) {
	return e <= 65535 ? String.fromCharCode(e) : (e -= 65536, String.fromCharCode((e >> 10) + 55296, (e & 1023) + 56320));
}
var a0 = /(?:[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?:[^\uD800-\uDBFF]|^)[\uDC00-\uDFFF])/, o0 = function(e, t) {
	this.line = e, this.column = t;
};
o0.prototype.offset = function(e) {
	return new o0(this.line, this.column + e);
};
var s0 = function(e, t, n) {
	this.start = t, this.end = n, e.sourceFile !== null && (this.source = e.sourceFile);
};
function c0(e, t) {
	for (var n = 1, r = 0;;) {
		var i = u1(e, r, t);
		if (i < 0) return new o0(n, t - r);
		++n, r = i;
	}
}
var l0 = {
	ecmaVersion: null,
	sourceType: "script",
	strict: !1,
	onInsertedSemicolon: null,
	onTrailingComma: null,
	allowReserved: null,
	allowReturnOutsideFunction: !1,
	allowImportExportEverywhere: !1,
	allowAwaitOutsideFunction: null,
	allowSuperOutsideMethod: null,
	allowHashBang: !1,
	checkPrivateFields: !0,
	locations: !1,
	startLocation: null,
	onToken: null,
	onComment: null,
	ranges: !1,
	program: null,
	sourceFile: null,
	directSourceFile: null,
	preserveParens: !1
}, u0 = !1;
function d0(e) {
	var t = {};
	for (var n in l0) t[n] = e && e0(e, n) ? e[n] : l0[n];
	if (t.ecmaVersion === "latest" ? t.ecmaVersion = 1e8 : t.ecmaVersion == null ? (!u0 && typeof console == "object" && console.warn && (u0 = !0, console.warn("Since Acorn 8.0.0, options.ecmaVersion is required.\nDefaulting to 2020, but this will stop working in the future.")), t.ecmaVersion = 11) : t.ecmaVersion >= 2015 && (t.ecmaVersion -= 2009), t.allowReserved ??= t.ecmaVersion < 5, e && e.allowHashBang != null || (t.allowHashBang = t.ecmaVersion >= 14), t0(t.onToken)) {
		var r = t.onToken;
		t.onToken = function(e) {
			return r.push(e);
		};
	}
	if (t0(t.onComment) && (t.onComment = function(e, t) {
		return function(n, r, i, a, o, s) {
			var c = {
				type: n ? "Block" : "Line",
				value: r,
				start: i,
				end: a
			};
			e.locations && (c.loc = new s0(this, o, s)), e.ranges && (c.range = [i, a]), t.push(c);
		};
	}(t, t.onComment)), t.sourceType === "commonjs" && t.allowAwaitOutsideFunction) throw Error("Cannot use allowAwaitOutsideFunction with sourceType: commonjs");
	return t;
}
var f0 = 1, p0 = 2, m0 = 4, h0 = 8, g0 = 16, _0 = 32, ev = 64, tv = 128, nv = 256, rv = 512, iv = 1024, av = f0 | p0 | nv;
function ov(e, t) {
	return p0 | (e ? m0 : 0) | (t ? h0 : 0);
}
var sv = 0, cv = 1, lv = 2, uv = 3, dv = 4, fv = 5, pv = function(e, t, n) {
	this.options = e = d0(e), this.sourceFile = e.sourceFile, this.keywords = r0(f_[e.ecmaVersion >= 6 ? 6 : e.sourceType === "module" ? "5module" : 5]);
	var r = "";
	e.allowReserved !== !0 && (r = u_[e.ecmaVersion >= 6 ? 6 : e.ecmaVersion === 5 ? 5 : 3], e.sourceType === "module" && (r += " await")), this.reservedWords = r0(r);
	var i = (r ? r + " " : "") + u_.strict;
	this.reservedWordsStrict = r0(i), this.reservedWordsStrictBind = r0(i + " " + u_.strictBind), this.input = String(t), this.containsEsc = !1, this.pos = n || 0, this.curLine = 1, e.startLocation ? (this.lineStart = this.pos - e.startLocation.column, this.curLine = e.startLocation.line) : n ? (this.lineStart = this.input.lastIndexOf("\n", n - 1) + 1, this.options.locations && (this.curLine = this.input.slice(0, this.lineStart).split(s1).length)) : this.lineStart = 0, this.type = J.eof, this.value = null, this.start = this.end = this.pos, this.startLoc = this.endLoc = this.curPosition(), this.lastTokEndLoc = this.lastTokStartLoc = null, this.lastTokStart = this.lastTokEnd = this.pos, this.context = this.initialContext(), this.exprAllowed = !0, this.inModule = e.sourceType === "module", this.strict = this.inModule || e.strict === !0 || this.strictDirective(this.pos), this.potentialArrowAt = -1, this.potentialArrowInForAwait = !1, this.statementStart = -1, this.yieldPos = this.awaitPos = this.awaitIdentPos = 0, this.labels = [], this.undefinedExports = Object.create(null), this.pos === 0 && e.allowHashBang && this.input.slice(0, 2) === "#!" && this.skipLineComment(2), this.scopeStack = [], this.enterScope(this.options.sourceType === "commonjs" ? p0 : f0), this.regexpState = null, this.privateNameStack = [];
}, mv = {
	inFunction: { configurable: !0 },
	inGenerator: { configurable: !0 },
	inAsync: { configurable: !0 },
	canAwait: { configurable: !0 },
	allowReturn: { configurable: !0 },
	allowSuper: { configurable: !0 },
	allowDirectSuper: { configurable: !0 },
	treatFunctionsAsVar: { configurable: !0 },
	allowNewDotTarget: { configurable: !0 },
	allowUsing: { configurable: !0 },
	inClassStaticBlock: { configurable: !0 }
};
pv.prototype.parse = function() {
	var e = this, t = this.options.program || this.startNode();
	return this.nextToken(), this.catchStackOverflow(function() {
		return e.parseTopLevel(t);
	});
}, mv.inFunction.get = function() {
	return (this.currentVarScope().flags & p0) > 0;
}, mv.inGenerator.get = function() {
	return (this.currentVarScope().flags & h0) > 0;
}, mv.inAsync.get = function() {
	return (this.currentVarScope().flags & m0) > 0;
}, mv.canAwait.get = function() {
	for (var e = this.scopeStack.length - 1; e >= 0; e--) {
		var t = this.scopeStack[e].flags;
		if (t & (nv | rv)) return !1;
		if (t & p0) return (t & m0) > 0;
	}
	return this.inModule && this.options.ecmaVersion >= 13 || this.options.allowAwaitOutsideFunction;
}, mv.allowReturn.get = function() {
	return !!(this.inFunction || this.options.allowReturnOutsideFunction && this.currentVarScope().flags & f0);
}, mv.allowSuper.get = function() {
	return (this.currentThisScope().flags & ev) > 0 || this.options.allowSuperOutsideMethod;
}, mv.allowDirectSuper.get = function() {
	return (this.currentThisScope().flags & tv) > 0;
}, mv.treatFunctionsAsVar.get = function() {
	return this.treatFunctionsAsVarInScope(this.currentScope());
}, mv.allowNewDotTarget.get = function() {
	for (var e = this.scopeStack.length - 1; e >= 0; e--) {
		var t = this.scopeStack[e].flags;
		if (t & (nv | rv) || t & p0 && !(t & g0)) return !0;
	}
	return !1;
}, mv.allowUsing.get = function() {
	var e = this.currentScope().flags;
	return !(e & iv || !this.inModule && e & f0);
}, mv.inClassStaticBlock.get = function() {
	return (this.currentVarScope().flags & nv) > 0;
}, pv.extend = function() {
	for (var e = [], t = arguments.length; t--;) e[t] = arguments[t];
	for (var n = this, r = 0; r < e.length; r++) n = e[r](n);
	return n;
}, pv.parse = function(e, t) {
	return new this(t, e).parse();
}, pv.parseExpressionAt = function(e, t, n) {
	var r = new this(n, e, t);
	return r.nextToken(), r.parseExpression();
}, pv.tokenizer = function(e, t) {
	return new this(t, e);
}, Object.defineProperties(pv.prototype, mv);
var hv = pv.prototype, gv = /^(?:'((?:\\[^]|[^'\\])*?)'|"((?:\\[^]|[^"\\])*?)")/;
hv.strictDirective = function(e) {
	if (this.options.ecmaVersion < 5) return !1;
	for (var t = m1(this.inModule);;) {
		t.lastIndex = e, e += t.exec(this.input)[0].length;
		var n = gv.exec(this.input.slice(e));
		if (!n) return !1;
		if ((n[1] || n[2]) === "use strict") {
			t.lastIndex = e + n[0].length;
			var r = t.exec(this.input), i = r.index + r[0].length, a = this.input.charAt(i);
			return i === this.input.length || a === ";" || a === "}" || s1.test(r[0]) && !(/[(`.[/*%<>=,?^&]/.test(a) || (a === "+" || a === "-") && this.input.charAt(i + 1) !== a || a === "!" && this.input.charAt(i + 1) === "=" || a === "i" && _v(this, i));
		}
		e += n[0].length, t.lastIndex = e, e += t.exec(this.input)[0].length, this.input[e] === ";" && e++;
	}
};
function _v(e, t) {
	for (var n = t + 1, r = Math.min(e.input.length, t + 11); n < r;) {
		var i = e.fullCharCodeAt(n);
		if (!e1(i, !0)) break;
		n += i <= 65535 ? 1 : 2;
	}
	return e.input.charCodeAt(n) === 92 ? !1 : n === t + 2 && e.input.slice(t, n) === "in" || n === t + 10 && e.input.slice(t, n) === "instanceof";
}
hv.eat = function(e) {
	return this.type === e && (this.next(), !0);
}, hv.isContextual = function(e) {
	return this.type === J.name && this.value === e && !this.containsEsc;
}, hv.eatContextual = function(e) {
	return this.isContextual(e) ? (this.next(), !0) : !1;
}, hv.catchStackOverflow = function(e) {
	try {
		return e();
	} catch (e) {
		if (e instanceof Error && (/\bstack\b.*\b(exceeded|overflow)\b/i.test(e.message) || /\btoo much recursion\b/i.test(e.message))) this.raise(this.start, "Not enough stack space to parse input");
		else throw e;
	}
}, hv.expectContextual = function(e) {
	this.eatContextual(e) || this.unexpected();
}, hv.canInsertSemicolon = function() {
	return this.type === J.eof || this.type === J.braceR || s1.test(this.input.slice(this.lastTokEnd, this.start));
}, hv.insertSemicolon = function() {
	if (this.canInsertSemicolon()) return this.options.onInsertedSemicolon && this.options.onInsertedSemicolon(this.lastTokEnd, this.lastTokEndLoc), !0;
}, hv.semicolon = function() {
	!this.eat(J.semi) && !this.insertSemicolon() && this.unexpected();
}, hv.afterTrailingComma = function(e, t) {
	if (this.type === e) return this.options.onTrailingComma && this.options.onTrailingComma(this.lastTokStart, this.lastTokStartLoc), t || this.next(), !0;
}, hv.expect = function(e) {
	this.eat(e) || this.unexpected();
}, hv.unexpected = function(e) {
	this.raise(e ?? this.start, "Unexpected token");
};
var ey = function() {
	this.shorthandAssign = this.trailingComma = this.parenthesizedAssign = this.parenthesizedBind = this.doubleProto = -1;
};
hv.checkPatternErrors = function(e, t) {
	if (e) {
		e.trailingComma > -1 && this.raiseRecoverable(e.trailingComma, "Comma is not permitted after the rest element");
		var n = t ? e.parenthesizedAssign : e.parenthesizedBind;
		n > -1 && this.raiseRecoverable(n, t ? "Assigning to rvalue" : "Parenthesized pattern");
	}
}, hv.checkExpressionErrors = function(e, t) {
	if (!e) return !1;
	var n = e.shorthandAssign, r = e.doubleProto;
	if (!t) return n >= 0 || r >= 0;
	n >= 0 && this.raise(n, "Shorthand property assignments are valid only in destructuring patterns"), r >= 0 && this.raiseRecoverable(r, "Redefinition of __proto__ property");
}, hv.checkYieldAwaitInDefaultParams = function() {
	this.yieldPos && (!this.awaitPos || this.yieldPos < this.awaitPos) && this.raise(this.yieldPos, "Yield expression cannot be a default value"), this.awaitPos && this.raise(this.awaitPos, "Await expression cannot be a default value");
}, hv.isSimpleAssignTarget = function(e) {
	return e.type === "ParenthesizedExpression" ? this.isSimpleAssignTarget(e.expression) : e.type === "Identifier" || e.type === "MemberExpression";
};
var Y = pv.prototype;
Y.parseTopLevel = function(e) {
	var t = Object.create(null);
	for (e.body ||= []; this.type !== J.eof;) {
		var n = this.parseStatement(null, !0, t);
		e.body.push(n);
	}
	if (this.inModule) for (var r = 0, i = Object.keys(this.undefinedExports); r < i.length; r += 1) {
		var a = i[r];
		this.raiseRecoverable(this.undefinedExports[a].start, "Export '" + a + "' is not defined");
	}
	return this.adaptDirectivePrologue(e.body), this.next(), e.sourceType = this.options.sourceType === "commonjs" ? "script" : this.options.sourceType, this.finishNode(e, "Program");
};
var ty = { kind: "loop" }, ny = { kind: "switch" };
Y.isLet = function(e) {
	if (this.options.ecmaVersion < 6 || !this.isContextual("let")) return !1;
	var t = m1(this.inModule);
	t.lastIndex = this.pos;
	var n = t.exec(this.input), r = this.pos + n[0].length, i = this.fullCharCodeAt(r);
	if (i === 91 || i === 92) return !0;
	if (e) return !1;
	if (i === 123) return !0;
	if (__(i)) {
		var a = r;
		do
			r += i <= 65535 ? 1 : 2;
		while (e1(i = this.fullCharCodeAt(r)));
		if (i === 92) return !0;
		var o = this.input.slice(a, r);
		if (!p_.test(o)) return !0;
	}
	return !1;
}, Y.isAsyncFunction = function() {
	if (this.options.ecmaVersion < 8 || !this.isContextual("async")) return !1;
	var e = m1(this.inModule);
	e.lastIndex = this.pos;
	var t = e.exec(this.input), n = this.pos + t[0].length, r;
	return !s1.test(this.input.slice(this.pos, n)) && this.input.slice(n, n + 8) === "function" && (n + 8 === this.input.length || !(e1(r = this.fullCharCodeAt(n + 8)) || r === 92));
}, Y.isUsingKeyword = function(e, t) {
	if (this.options.ecmaVersion < 17 || !this.isContextual(e ? "await" : "using")) return !1;
	var n = m1(this.inModule);
	n.lastIndex = this.pos;
	var r = n.exec(this.input), i = this.pos + r[0].length;
	if (s1.test(this.input.slice(this.pos, i))) return !1;
	if (e) {
		var a = i + 5, o;
		if (this.input.slice(i, a) !== "using" || a === this.input.length || e1(o = this.fullCharCodeAt(a)) || o === 92) return !1;
		n.lastIndex = a;
		var s = n.exec(this.input);
		if (i = a + s[0].length, s && s1.test(this.input.slice(a, i))) return !1;
	}
	var c = this.fullCharCodeAt(i);
	if (!__(c) && c !== 92) return !1;
	var l = i;
	do
		i += c <= 65535 ? 1 : 2;
	while (e1(c = this.fullCharCodeAt(i)));
	if (c === 92) return !0;
	var u = this.input.slice(l, i);
	if (p_.test(u)) return !1;
	if (t && !e && u === "of") {
		n.lastIndex = i;
		var d = n.exec(this.input);
		if (i += d[0].length, this.input.charCodeAt(i) !== 61 || (c = this.input.charCodeAt(i + 1)) === 61 || c === 62) return !1;
	}
	return !0;
}, Y.isAwaitUsing = function(e) {
	return this.isUsingKeyword(!0, e);
}, Y.isUsing = function(e) {
	return this.isUsingKeyword(!1, e);
}, Y.parseStatement = function(e, t, n) {
	var r = this.type, i = this.startNode(), a;
	switch (this.statementStart = this.start, this.isLet(e) && (r = J._var, a = "let"), r) {
		case J._break:
		case J._continue: return this.parseBreakContinueStatement(i, r.keyword);
		case J._debugger: return this.parseDebuggerStatement(i);
		case J._do: return this.parseDoStatement(i);
		case J._for: return this.parseForStatement(i);
		case J._function: return e && (this.strict || e !== "if" && e !== "label") && this.options.ecmaVersion >= 6 && this.unexpected(), this.parseFunctionStatement(i, !1, !e);
		case J._class: return e && this.unexpected(), this.parseClass(i, !0);
		case J._if: return this.parseIfStatement(i);
		case J._return: return this.parseReturnStatement(i);
		case J._switch: return this.parseSwitchStatement(i);
		case J._throw: return this.parseThrowStatement(i);
		case J._try: return this.parseTryStatement(i);
		case J._const:
		case J._var: return a ||= this.value, e && a !== "var" && this.unexpected(), this.parseVarStatement(i, a);
		case J._while: return this.parseWhileStatement(i);
		case J._with: return this.parseWithStatement(i);
		case J.braceL: return this.parseBlock(!0, i);
		case J.semi: return this.parseEmptyStatement(i);
		case J._export:
		case J._import:
			if (this.options.ecmaVersion > 10 && r === J._import) {
				var o = m1(this.inModule);
				o.lastIndex = this.pos;
				var s = o.exec(this.input), c = this.pos + s[0].length, l = this.input.charCodeAt(c);
				if (l === 40 || l === 46) return this.parseExpressionStatement(i, this.parseExpression());
			}
			return this.options.allowImportExportEverywhere || (t || this.raise(this.start, "'import' and 'export' may only appear at the top level"), this.inModule || this.raise(this.start, "'import' and 'export' may appear only with 'sourceType: module'")), r === J._import ? this.parseImport(i) : this.parseExport(i, n);
		default:
			if (this.isAsyncFunction()) return e && this.unexpected(), this.next(), this.parseFunctionStatement(i, !0, !e);
			var u = this.isAwaitUsing(!1) ? "await using" : this.isUsing(!1) ? "using" : null;
			if (u) return this.allowUsing || this.raise(this.start, "Using declaration cannot appear in the top level when source type is `script` or in the bare case statement"), e && this.raise(this.start, "Using declaration is not allowed in single-statement positions"), u === "await using" && (this.canAwait || this.raise(this.start, "Await using cannot appear outside of async function"), this.next()), this.next(), this.parseVar(i, !1, u), this.semicolon(), this.finishNode(i, "VariableDeclaration");
			var d = this.value, f = this.parseExpression();
			return r === J.name && f.type === "Identifier" && this.eat(J.colon) ? this.parseLabeledStatement(i, d, f, e) : this.parseExpressionStatement(i, f);
	}
}, Y.parseBreakContinueStatement = function(e, t) {
	var n = t === "break";
	this.next(), this.eat(J.semi) || this.insertSemicolon() ? e.label = null : this.type === J.name ? (e.label = this.parseIdent(!0), this.semicolon()) : this.unexpected();
	for (var r = 0; r < this.labels.length; ++r) {
		var i = this.labels[r];
		if ((e.label == null || i.name === e.label.name) && (i.kind != null && (n || i.kind === "loop") || e.label && n)) break;
	}
	return r === this.labels.length && this.raise(e.start, "Unsyntactic " + t), this.finishNode(e, n ? "BreakStatement" : "ContinueStatement");
}, Y.parseDebuggerStatement = function(e) {
	return this.next(), this.semicolon(), this.finishNode(e, "DebuggerStatement");
}, Y.parseDoStatement = function(e) {
	return this.next(), this.labels.push(ty), e.body = this.parseStatement("do"), this.labels.pop(), this.expect(J._while), e.test = this.parseParenExpression(), this.options.ecmaVersion >= 6 ? this.eat(J.semi) : this.semicolon(), this.finishNode(e, "DoWhileStatement");
}, Y.parseForStatement = function(e) {
	this.next();
	var t = this.options.ecmaVersion >= 9 && this.canAwait && this.eatContextual("await") ? this.lastTokStart : -1;
	if (this.labels.push(ty), this.enterScope(0), this.expect(J.parenL), this.type === J.semi) return t > -1 && this.unexpected(t), this.parseFor(e, null);
	var n = this.isLet();
	if (this.type === J._var || this.type === J._const || n) {
		var r = this.startNode(), i = n ? "let" : this.value;
		return this.next(), this.parseVar(r, !0, i), this.finishNode(r, "VariableDeclaration"), this.parseForAfterInit(e, r, t);
	}
	var a = this.isContextual("let"), o = !1, s = this.isUsing(!0) ? "using" : this.isAwaitUsing(!0) ? "await using" : null;
	if (s) {
		var c = this.startNode();
		return this.next(), s === "await using" && (this.canAwait || this.raise(this.start, "Await using cannot appear outside of async function"), this.next()), this.parseVar(c, !0, s), this.finishNode(c, "VariableDeclaration"), this.parseForAfterInit(e, c, t);
	}
	var l = this.containsEsc, u = new ey(), d = this.start, f = t > -1 ? this.parseExprSubscripts(u, "await") : this.parseExpression(!0, u);
	return this.type === J._in || (o = this.options.ecmaVersion >= 6 && this.isContextual("of")) ? (t > -1 ? (this.type === J._in && this.unexpected(t), e.await = !0) : o && this.options.ecmaVersion >= 8 && (f.start === d && !l && f.type === "Identifier" && f.name === "async" ? this.unexpected() : this.options.ecmaVersion >= 9 && (e.await = !1)), a && o && this.raise(f.start, "The left-hand side of a for-of loop may not start with 'let'."), this.toAssignable(f, !1, u), this.checkLValPattern(f), this.parseForIn(e, f)) : (this.checkExpressionErrors(u, !0), t > -1 && this.unexpected(t), this.parseFor(e, f));
}, Y.parseForAfterInit = function(e, t, n) {
	return (this.type === J._in || this.options.ecmaVersion >= 6 && this.isContextual("of")) && t.declarations.length === 1 ? (this.type === J._in ? (t.kind !== "using" && t.kind !== "await using" || t.declarations[0].init || this.raise(this.start, "Using declaration is not allowed in for-in loops"), this.options.ecmaVersion >= 9 && n > -1 && this.unexpected(n)) : this.options.ecmaVersion >= 9 && (e.await = n > -1), this.parseForIn(e, t)) : (n > -1 && this.unexpected(n), this.parseFor(e, t));
}, Y.parseFunctionStatement = function(e, t, n) {
	return this.next(), this.parseFunction(e, iy | (n ? 0 : ay), !1, t);
}, Y.parseIfStatement = function(e) {
	return this.next(), e.test = this.parseParenExpression(), e.consequent = this.parseStatement("if"), e.alternate = this.eat(J._else) ? this.parseStatement("if") : null, this.finishNode(e, "IfStatement");
}, Y.parseReturnStatement = function(e) {
	return this.allowReturn || this.raise(this.start, "'return' outside of function"), this.next(), this.eat(J.semi) || this.insertSemicolon() ? e.argument = null : (e.argument = this.parseExpression(), this.semicolon()), this.finishNode(e, "ReturnStatement");
}, Y.parseSwitchStatement = function(e) {
	this.next(), e.discriminant = this.parseParenExpression(), e.cases = [], this.expect(J.braceL), this.labels.push(ny), this.enterScope(iv);
	for (var t, n = !1; this.type !== J.braceR;) if (this.type === J._case || this.type === J._default) {
		var r = this.type === J._case;
		t && this.finishNode(t, "SwitchCase"), e.cases.push(t = this.startNode()), t.consequent = [], this.next(), r ? t.test = this.parseExpression() : (n && this.raiseRecoverable(this.lastTokStart, "Multiple default clauses"), n = !0, t.test = null), this.expect(J.colon);
	} else t || this.unexpected(), t.consequent.push(this.parseStatement(null));
	return this.exitScope(), t && this.finishNode(t, "SwitchCase"), this.next(), this.labels.pop(), this.finishNode(e, "SwitchStatement");
}, Y.parseThrowStatement = function(e) {
	return this.next(), s1.test(this.input.slice(this.lastTokEnd, this.start)) && this.raise(this.lastTokEnd, "Illegal newline after throw"), e.argument = this.parseExpression(), this.semicolon(), this.finishNode(e, "ThrowStatement");
};
var ry = [];
Y.parseCatchClauseParam = function() {
	var e = this.parseBindingAtom(), t = e.type === "Identifier";
	return this.enterScope(t ? _0 : 0), this.checkLValPattern(e, t ? dv : lv), this.expect(J.parenR), e;
}, Y.parseTryStatement = function(e) {
	if (this.next(), e.block = this.parseBlock(), e.handler = null, this.type === J._catch) {
		var t = this.startNode();
		this.next(), this.eat(J.parenL) ? t.param = this.parseCatchClauseParam() : (this.options.ecmaVersion < 10 && this.unexpected(), t.param = null, this.enterScope(0)), t.body = this.parseBlock(!1), this.exitScope(), e.handler = this.finishNode(t, "CatchClause");
	}
	return e.finalizer = this.eat(J._finally) ? this.parseBlock() : null, !e.handler && !e.finalizer && this.raise(e.start, "Missing catch or finally clause"), this.finishNode(e, "TryStatement");
}, Y.parseVarStatement = function(e, t, n) {
	return this.next(), this.parseVar(e, !1, t, n), this.semicolon(), this.finishNode(e, "VariableDeclaration");
}, Y.parseWhileStatement = function(e) {
	return this.next(), e.test = this.parseParenExpression(), this.labels.push(ty), e.body = this.parseStatement("while"), this.labels.pop(), this.finishNode(e, "WhileStatement");
}, Y.parseWithStatement = function(e) {
	return this.strict && this.raise(this.start, "'with' in strict mode"), this.next(), e.object = this.parseParenExpression(), e.body = this.parseStatement("with"), this.finishNode(e, "WithStatement");
}, Y.parseEmptyStatement = function(e) {
	return this.next(), this.finishNode(e, "EmptyStatement");
}, Y.parseLabeledStatement = function(e, t, n, r) {
	for (var i = 0, a = this.labels; i < a.length; i += 1) a[i].name === t && this.raise(n.start, "Label '" + t + "' is already declared");
	for (var o = this.type.isLoop ? "loop" : this.type === J._switch ? "switch" : null, s = this.labels.length - 1; s >= 0; s--) {
		var c = this.labels[s];
		if (c.statementStart === e.start) c.statementStart = this.start, c.kind = o;
		else break;
	}
	return this.labels.push({
		name: t,
		kind: o,
		statementStart: this.start
	}), e.body = this.parseStatement(r ? r.indexOf("label") === -1 ? r + "label" : r : "label"), this.labels.pop(), e.label = n, this.finishNode(e, "LabeledStatement");
}, Y.parseExpressionStatement = function(e, t) {
	return e.expression = t, this.semicolon(), this.finishNode(e, "ExpressionStatement");
}, Y.parseBlock = function(e, t, n) {
	for (e === void 0 && (e = !0), t === void 0 && (t = this.startNode()), t.body = [], this.expect(J.braceL), e && this.enterScope(0); this.type !== J.braceR;) {
		var r = this.parseStatement(null);
		t.body.push(r);
	}
	return n && (this.strict = !1), this.next(), e && this.exitScope(), this.finishNode(t, "BlockStatement");
}, Y.parseFor = function(e, t) {
	return e.init = t, this.expect(J.semi), e.test = this.type === J.semi ? null : this.parseExpression(), this.expect(J.semi), e.update = this.type === J.parenR ? null : this.parseExpression(), this.expect(J.parenR), e.body = this.parseStatement("for"), this.exitScope(), this.labels.pop(), this.finishNode(e, "ForStatement");
}, Y.parseForIn = function(e, t) {
	var n = this.type === J._in;
	return this.next(), t.type === "VariableDeclaration" && t.declarations[0].init != null && (!n || this.options.ecmaVersion < 8 || this.strict || t.kind !== "var" || t.declarations[0].id.type !== "Identifier") && this.raise(t.start, (n ? "for-in" : "for-of") + " loop variable declaration may not have an initializer"), e.left = t, e.right = n ? this.parseExpression() : this.parseMaybeAssign(), this.expect(J.parenR), e.body = this.parseStatement("for"), this.exitScope(), this.labels.pop(), this.finishNode(e, n ? "ForInStatement" : "ForOfStatement");
}, Y.parseVar = function(e, t, n, r) {
	for (e.declarations = [], e.kind = n;;) {
		var i = this.startNode();
		if (this.parseVarId(i, n), this.eat(J.eq) ? i.init = this.parseMaybeAssign(t) : !r && (n === "const" || n === "using" || n === "await using" || i.id.type !== "Identifier") && !(t && (this.type === J._in || this.options.ecmaVersion >= 6 && this.isContextual("of"))) ? this.raise(this.lastTokEnd, i.id.type === "Identifier" ? "Missing initializer in " + n + " declaration" : "Complex binding patterns require an initialization value") : i.init = null, e.declarations.push(this.finishNode(i, "VariableDeclarator")), !this.eat(J.comma)) break;
	}
	return e;
}, Y.parseVarId = function(e, t) {
	e.id = t === "using" || t === "await using" ? this.parseIdent() : this.parseBindingAtom(), this.checkLValPattern(e.id, t === "var" ? cv : lv, !1);
};
var iy = 1, ay = 2, oy = 4;
Y.parseFunction = function(e, t, n, r, i) {
	this.initFunction(e), (this.options.ecmaVersion >= 9 || this.options.ecmaVersion >= 6 && !r) && (this.type === J.star && t & ay && this.unexpected(), e.generator = this.eat(J.star)), this.options.ecmaVersion >= 8 && (e.async = !!r), t & iy && (e.id = t & oy && this.type !== J.name ? null : this.parseIdent(), e.id && !(t & ay) && this.checkLValSimple(e.id, this.strict || e.generator || e.async ? this.treatFunctionsAsVar ? cv : lv : uv));
	var a = this.yieldPos, o = this.awaitPos, s = this.awaitIdentPos;
	return this.yieldPos = 0, this.awaitPos = 0, this.awaitIdentPos = 0, this.enterScope(ov(e.async, e.generator)), t & iy || (e.id = this.type === J.name ? this.parseIdent() : null), this.parseFunctionParams(e), this.parseFunctionBody(e, n, !1, i), this.yieldPos = a, this.awaitPos = o, this.awaitIdentPos = s, this.finishNode(e, t & iy ? "FunctionDeclaration" : "FunctionExpression");
}, Y.parseFunctionParams = function(e) {
	this.expect(J.parenL), e.params = this.parseBindingList(J.parenR, !1, this.options.ecmaVersion >= 8), this.checkYieldAwaitInDefaultParams();
}, Y.parseClass = function(e, t) {
	this.next();
	var n = this.strict;
	this.strict = !0, this.parseClassId(e, t), this.parseClassSuper(e);
	var r = this.enterClassBody(), i = this.startNode(), a = !1;
	for (i.body = [], this.expect(J.braceL); this.type !== J.braceR;) {
		var o = this.parseClassElement(e.superClass !== null);
		o && (i.body.push(o), o.type === "MethodDefinition" && o.kind === "constructor" ? (a && this.raiseRecoverable(o.start, "Duplicate constructor in the same class"), a = !0) : o.key && o.key.type === "PrivateIdentifier" && sy(r, o) && this.raiseRecoverable(o.key.start, "Identifier '#" + o.key.name + "' has already been declared"));
	}
	return this.strict = n, this.next(), e.body = this.finishNode(i, "ClassBody"), this.exitClassBody(), this.finishNode(e, t ? "ClassDeclaration" : "ClassExpression");
}, Y.parseClassElement = function(e) {
	if (this.eat(J.semi)) return null;
	var t = this.options.ecmaVersion, n = this.startNode(), r = "", i = !1, a = !1, o = "method", s = !1;
	if (this.eatContextual("static")) {
		if (t >= 13 && this.eat(J.braceL)) return this.parseClassStaticBlock(n), n;
		this.isClassElementNameStart() || this.type === J.star ? s = !0 : r = "static";
	}
	if (n.static = s, !r && t >= 8 && this.eatContextual("async") && ((this.isClassElementNameStart() || this.type === J.star) && !this.canInsertSemicolon() ? a = !0 : r = "async"), !r && (t >= 9 || !a) && this.eat(J.star) && (i = !0), !r && !a && !i) {
		var c = this.value;
		(this.eatContextual("get") || this.eatContextual("set")) && (this.isClassElementNameStart() ? o = c : r = c);
	}
	if (r ? (n.computed = !1, n.key = this.startNodeAt(this.lastTokStart, this.lastTokStartLoc), n.key.name = r, this.finishNode(n.key, "Identifier")) : this.parseClassElementName(n), t < 13 || this.type === J.parenL || o !== "method" || i || a) {
		var l = !n.static && cy(n, "constructor"), u = l && e;
		l && o !== "method" && this.raise(n.key.start, "Constructor can't have get/set modifier"), n.kind = l ? "constructor" : o, this.parseClassMethod(n, i, a, u);
	} else this.parseClassField(n);
	return n;
}, Y.isClassElementNameStart = function() {
	return this.type === J.name || this.type === J.privateId || this.type === J.num || this.type === J.string || this.type === J.bracketL || this.type.keyword;
}, Y.parseClassElementName = function(e) {
	this.type === J.privateId ? (this.value === "constructor" && this.raise(this.start, "Classes can't have an element named '#constructor'"), e.computed = !1, e.key = this.parsePrivateIdent()) : this.parsePropertyName(e);
}, Y.parseClassMethod = function(e, t, n, r) {
	var i = e.key;
	e.kind === "constructor" ? (t && this.raise(i.start, "Constructor can't be a generator"), n && this.raise(i.start, "Constructor can't be an async method")) : e.static && cy(e, "prototype") && this.raise(i.start, "Classes may not have a static property named prototype");
	var a = e.value = this.parseMethod(t, n, r);
	return e.kind === "get" && a.params.length !== 0 && this.raiseRecoverable(a.start, "getter should have no params"), e.kind === "set" && a.params.length !== 1 && this.raiseRecoverable(a.start, "setter should have exactly one param"), e.kind === "set" && a.params[0].type === "RestElement" && this.raiseRecoverable(a.params[0].start, "Setter cannot use rest params"), this.finishNode(e, "MethodDefinition");
}, Y.parseClassField = function(e) {
	return cy(e, "constructor") ? this.raise(e.key.start, "Classes can't have a field named 'constructor'") : e.static && cy(e, "prototype") && this.raise(e.key.start, "Classes can't have a static field named 'prototype'"), this.eat(J.eq) ? (this.enterScope(rv | ev), e.value = this.parseMaybeAssign(), this.exitScope()) : e.value = null, this.semicolon(), this.finishNode(e, "PropertyDefinition");
}, Y.parseClassStaticBlock = function(e) {
	e.body = [];
	var t = this.labels;
	for (this.labels = [], this.enterScope(nv | ev); this.type !== J.braceR;) {
		var n = this.parseStatement(null);
		e.body.push(n);
	}
	return this.next(), this.exitScope(), this.labels = t, this.finishNode(e, "StaticBlock");
}, Y.parseClassId = function(e, t) {
	this.type === J.name ? (e.id = this.parseIdent(), t ? this.checkLValSimple(e.id, lv, !1) : this.strict && this.reservedWordsStrictBind.test(e.id.name) && this.raiseRecoverable(e.id.start, "Binding " + e.id.name + " in strict mode")) : (t === !0 && this.unexpected(), e.id = null);
}, Y.parseClassSuper = function(e) {
	e.superClass = this.eat(J._extends) ? this.parseExprSubscripts(null, !1) : null;
}, Y.enterClassBody = function() {
	var e = {
		declared: Object.create(null),
		used: []
	};
	return this.privateNameStack.push(e), e.declared;
}, Y.exitClassBody = function() {
	var e = this.privateNameStack.pop(), t = e.declared, n = e.used;
	if (this.options.checkPrivateFields) for (var r = this.privateNameStack.length, i = r === 0 ? null : this.privateNameStack[r - 1], a = 0; a < n.length; ++a) {
		var o = n[a];
		e0(t, o.name) || (i ? i.used.push(o) : this.raiseRecoverable(o.start, "Private field '#" + o.name + "' must be declared in an enclosing class"));
	}
};
function sy(e, t) {
	var n = t.key.name, r = e[n], i = "true";
	return t.type === "MethodDefinition" && (t.kind === "get" || t.kind === "set") && (i = (t.static ? "s" : "i") + t.kind), r === "iget" && i === "iset" || r === "iset" && i === "iget" || r === "sget" && i === "sset" || r === "sset" && i === "sget" ? (e[n] = "true", !1) : r ? !0 : (e[n] = i, !1);
}
function cy(e, t) {
	var n = e.computed, r = e.key;
	return !n && (r.type === "Identifier" && r.name === t || r.type === "Literal" && r.value === t);
}
Y.parseExportAllDeclaration = function(e, t) {
	return this.options.ecmaVersion >= 11 && (this.eatContextual("as") ? (e.exported = this.parseModuleExportName(), this.checkExport(t, e.exported, this.lastTokStart)) : e.exported = null), this.expectContextual("from"), this.type !== J.string && this.unexpected(), e.source = this.parseExprAtom(), this.options.ecmaVersion >= 16 && (e.attributes = this.parseWithClause()), this.semicolon(), this.finishNode(e, "ExportAllDeclaration");
}, Y.parseExport = function(e, t) {
	if (this.next(), this.eat(J.star)) return this.parseExportAllDeclaration(e, t);
	if (this.eat(J._default)) return this.checkExport(t, "default", this.lastTokStart), e.declaration = this.parseExportDefaultDeclaration(), this.finishNode(e, "ExportDefaultDeclaration");
	if (this.shouldParseExportStatement()) e.declaration = this.parseExportDeclaration(e), e.declaration.type === "VariableDeclaration" ? this.checkVariableExport(t, e.declaration.declarations) : this.checkExport(t, e.declaration.id, e.declaration.id.start), e.specifiers = [], e.source = null, this.options.ecmaVersion >= 16 && (e.attributes = []);
	else {
		if (e.declaration = null, e.specifiers = this.parseExportSpecifiers(t), this.eatContextual("from")) this.type !== J.string && this.unexpected(), e.source = this.parseExprAtom(), this.options.ecmaVersion >= 16 && (e.attributes = this.parseWithClause());
		else {
			for (var n = 0, r = e.specifiers; n < r.length; n += 1) {
				var i = r[n];
				this.checkUnreserved(i.local), this.checkLocalExport(i.local), i.local.type === "Literal" && this.raise(i.local.start, "A string literal cannot be used as an exported binding without `from`.");
			}
			e.source = null, this.options.ecmaVersion >= 16 && (e.attributes = []);
		}
		this.semicolon();
	}
	return this.finishNode(e, "ExportNamedDeclaration");
}, Y.parseExportDeclaration = function(e) {
	return this.parseStatement(null);
}, Y.parseExportDefaultDeclaration = function() {
	var e;
	if (this.type === J._function || (e = this.isAsyncFunction())) {
		var t = this.startNode();
		return this.next(), e && this.next(), this.parseFunction(t, iy | oy, !1, e);
	}
	if (this.type === J._class) {
		var n = this.startNode();
		return this.parseClass(n, "nullableID");
	}
	var r = this.parseMaybeAssign();
	return this.semicolon(), r;
}, Y.checkExport = function(e, t, n) {
	e && (typeof t != "string" && (t = t.type === "Identifier" ? t.name : t.value), e0(e, t) && this.raiseRecoverable(n, "Duplicate export '" + t + "'"), e[t] = !0);
}, Y.checkPatternExport = function(e, t) {
	var n = t.type;
	if (n === "Identifier") this.checkExport(e, t, t.start);
	else if (n === "ObjectPattern") for (var r = 0, i = t.properties; r < i.length; r += 1) {
		var a = i[r];
		this.checkPatternExport(e, a);
	}
	else if (n === "ArrayPattern") for (var o = 0, s = t.elements; o < s.length; o += 1) {
		var c = s[o];
		c && this.checkPatternExport(e, c);
	}
	else n === "Property" ? this.checkPatternExport(e, t.value) : n === "AssignmentPattern" ? this.checkPatternExport(e, t.left) : n === "RestElement" && this.checkPatternExport(e, t.argument);
}, Y.checkVariableExport = function(e, t) {
	if (e) for (var n = 0, r = t; n < r.length; n += 1) {
		var i = r[n];
		this.checkPatternExport(e, i.id);
	}
}, Y.shouldParseExportStatement = function() {
	return this.type.keyword === "var" || this.type.keyword === "const" || this.type.keyword === "class" || this.type.keyword === "function" || this.isLet() || this.isAsyncFunction();
}, Y.parseExportSpecifier = function(e) {
	var t = this.startNode();
	return t.local = this.parseModuleExportName(), t.exported = this.eatContextual("as") ? this.parseModuleExportName() : t.local, this.checkExport(e, t.exported, t.exported.start), this.finishNode(t, "ExportSpecifier");
}, Y.parseExportSpecifiers = function(e) {
	var t = [], n = !0;
	for (this.expect(J.braceL); !this.eat(J.braceR);) {
		if (n) n = !1;
		else if (this.expect(J.comma), this.afterTrailingComma(J.braceR)) break;
		t.push(this.parseExportSpecifier(e));
	}
	return t;
}, Y.parseImport = function(e) {
	return this.next(), this.type === J.string ? (e.specifiers = ry, e.source = this.parseExprAtom()) : (e.specifiers = this.parseImportSpecifiers(), this.expectContextual("from"), e.source = this.type === J.string ? this.parseExprAtom() : this.unexpected()), this.options.ecmaVersion >= 16 && (e.attributes = this.parseWithClause()), this.semicolon(), this.finishNode(e, "ImportDeclaration");
}, Y.parseImportSpecifier = function() {
	var e = this.startNode();
	return e.imported = this.parseModuleExportName(), this.eatContextual("as") ? e.local = this.parseIdent() : (this.checkUnreserved(e.imported), e.local = e.imported), this.checkLValSimple(e.local, lv), this.finishNode(e, "ImportSpecifier");
}, Y.parseImportDefaultSpecifier = function() {
	var e = this.startNode();
	return e.local = this.parseIdent(), this.checkLValSimple(e.local, lv), this.finishNode(e, "ImportDefaultSpecifier");
}, Y.parseImportNamespaceSpecifier = function() {
	var e = this.startNode();
	return this.next(), this.expectContextual("as"), e.local = this.parseIdent(), this.checkLValSimple(e.local, lv), this.finishNode(e, "ImportNamespaceSpecifier");
}, Y.parseImportSpecifiers = function() {
	var e = [], t = !0;
	if (this.type === J.name && (e.push(this.parseImportDefaultSpecifier()), !this.eat(J.comma))) return e;
	if (this.type === J.star) return e.push(this.parseImportNamespaceSpecifier()), e;
	for (this.expect(J.braceL); !this.eat(J.braceR);) {
		if (t) t = !1;
		else if (this.expect(J.comma), this.afterTrailingComma(J.braceR)) break;
		e.push(this.parseImportSpecifier());
	}
	return e;
}, Y.parseWithClause = function() {
	var e = [];
	if (!this.eat(J._with)) return e;
	this.expect(J.braceL);
	for (var t = {}, n = !0; !this.eat(J.braceR);) {
		if (n) n = !1;
		else if (this.expect(J.comma), this.afterTrailingComma(J.braceR)) break;
		var r = this.parseImportAttribute(), i = r.key.type === "Identifier" ? r.key.name : r.key.value;
		e0(t, i) && this.raiseRecoverable(r.key.start, "Duplicate attribute key '" + i + "'"), t[i] = !0, e.push(r);
	}
	return e;
}, Y.parseImportAttribute = function() {
	var e = this.startNode();
	return e.key = this.type === J.string ? this.parseExprAtom() : this.parseIdent(this.options.allowReserved !== "never"), this.expect(J.colon), this.type !== J.string && this.unexpected(), e.value = this.parseExprAtom(), this.finishNode(e, "ImportAttribute");
}, Y.parseModuleExportName = function() {
	if (this.options.ecmaVersion >= 13 && this.type === J.string) {
		var e = this.parseLiteral(this.value);
		return a0.test(e.value) && this.raise(e.start, "An export name cannot include a lone surrogate."), e;
	}
	return this.parseIdent(!0);
}, Y.adaptDirectivePrologue = function(e) {
	for (var t = 0; t < e.length && this.isDirectiveCandidate(e[t]); ++t) e[t].directive = e[t].expression.raw.slice(1, -1);
}, Y.isDirectiveCandidate = function(e) {
	return this.options.ecmaVersion >= 5 && e.type === "ExpressionStatement" && e.expression.type === "Literal" && typeof e.expression.value == "string" && (this.input[e.start] === "\"" || this.input[e.start] === "'");
};
var ly = pv.prototype;
ly.toAssignable = function(e, t, n) {
	if (this.options.ecmaVersion >= 6 && e) switch (e.type) {
		case "Identifier":
			this.inAsync && e.name === "await" && this.raise(e.start, "Cannot use 'await' as identifier inside an async function");
			break;
		case "ObjectPattern":
		case "ArrayPattern":
		case "AssignmentPattern":
		case "RestElement": break;
		case "ObjectExpression":
			e.type = "ObjectPattern", n && this.checkPatternErrors(n, !0);
			for (var r = 0, i = e.properties; r < i.length; r += 1) {
				var a = i[r];
				this.toAssignable(a, t), a.type === "RestElement" && (a.argument.type === "ArrayPattern" || a.argument.type === "ObjectPattern") && this.raise(a.argument.start, "Unexpected token");
			}
			break;
		case "Property":
			e.kind !== "init" && this.raise(e.key.start, "Object pattern can't contain getter or setter"), this.toAssignable(e.value, t);
			break;
		case "ArrayExpression":
			e.type = "ArrayPattern", n && this.checkPatternErrors(n, !0), this.toAssignableList(e.elements, t);
			break;
		case "SpreadElement":
			e.type = "RestElement", this.toAssignable(e.argument, t), e.argument.type === "AssignmentPattern" && this.raise(e.argument.start, "Rest elements cannot have a default value");
			break;
		case "AssignmentExpression":
			e.operator !== "=" && this.raise(e.left.end, "Only '=' operator can be used for specifying default value."), e.type = "AssignmentPattern", delete e.operator, this.toAssignable(e.left, t);
			break;
		case "ParenthesizedExpression":
			this.toAssignable(e.expression, t, n);
			break;
		case "ChainExpression":
			this.raiseRecoverable(e.start, "Optional chaining cannot appear in left-hand side");
			break;
		case "MemberExpression": if (!t) break;
		default: this.raise(e.start, "Assigning to rvalue");
	}
	else n && this.checkPatternErrors(n, !0);
	return e;
}, ly.toAssignableList = function(e, t) {
	for (var n = e.length, r = 0; r < n; r++) {
		var i = e[r];
		i && this.toAssignable(i, t);
	}
	if (n) {
		var a = e[n - 1];
		this.options.ecmaVersion === 6 && t && a && a.type === "RestElement" && a.argument.type !== "Identifier" && this.unexpected(a.argument.start);
	}
	return e;
}, ly.parseSpread = function(e) {
	var t = this.startNode();
	return this.next(), t.argument = this.parseMaybeAssign(!1, e), this.finishNode(t, "SpreadElement");
}, ly.parseRestBinding = function() {
	var e = this.startNode();
	return this.next(), this.options.ecmaVersion === 6 && this.type !== J.name && this.unexpected(), e.argument = this.parseBindingAtom(), this.finishNode(e, "RestElement");
}, ly.parseBindingAtom = function() {
	if (this.options.ecmaVersion >= 6) switch (this.type) {
		case J.bracketL:
			var e = this.startNode();
			return this.next(), e.elements = this.parseBindingList(J.bracketR, !0, !0), this.finishNode(e, "ArrayPattern");
		case J.braceL: return this.parseObj(!0);
	}
	return this.parseIdent();
}, ly.parseBindingList = function(e, t, n, r) {
	for (var i = [], a = !0; !this.eat(e);) if (a ? a = !1 : this.expect(J.comma), t && this.type === J.comma) i.push(null);
	else if (n && this.afterTrailingComma(e)) break;
	else if (this.type === J.ellipsis) {
		var o = this.parseRestBinding();
		this.parseBindingListItem(o), i.push(o), this.type === J.comma && this.raiseRecoverable(this.start, "Comma is not permitted after the rest element"), this.expect(e);
		break;
	} else i.push(this.parseAssignableListItem(r));
	return i;
}, ly.parseAssignableListItem = function(e) {
	var t = this.parseMaybeDefault(this.start, this.startLoc);
	return this.parseBindingListItem(t), t;
}, ly.parseBindingListItem = function(e) {
	return e;
}, ly.parseMaybeDefault = function(e, t, n) {
	if (n ||= this.parseBindingAtom(), this.options.ecmaVersion < 6 || !this.eat(J.eq)) return n;
	var r = this.startNodeAt(e, t);
	return r.left = n, r.right = this.parseMaybeAssign(), this.finishNode(r, "AssignmentPattern");
}, ly.checkLValSimple = function(e, t, n) {
	t === void 0 && (t = sv);
	var r = t !== sv;
	switch (e.type) {
		case "Identifier":
			this.strict && this.reservedWordsStrictBind.test(e.name) && this.raiseRecoverable(e.start, (r ? "Binding " : "Assigning to ") + e.name + " in strict mode"), r && (t === lv && e.name === "let" && this.raiseRecoverable(e.start, "let is disallowed as a lexically bound name"), n && (e0(n, e.name) && this.raiseRecoverable(e.start, "Argument name clash"), n[e.name] = !0), t !== fv && this.declareName(e.name, t, e.start));
			break;
		case "ChainExpression":
			this.raiseRecoverable(e.start, "Optional chaining cannot appear in left-hand side");
			break;
		case "MemberExpression":
			r && this.raiseRecoverable(e.start, "Binding member expression");
			break;
		case "ParenthesizedExpression": return r && this.raiseRecoverable(e.start, "Binding parenthesized expression"), this.checkLValSimple(e.expression, t, n);
		default: this.raise(e.start, (r ? "Binding" : "Assigning to") + " rvalue");
	}
}, ly.checkLValPattern = function(e, t, n) {
	switch (t === void 0 && (t = sv), e.type) {
		case "ObjectPattern":
			for (var r = 0, i = e.properties; r < i.length; r += 1) {
				var a = i[r];
				this.checkLValInnerPattern(a, t, n);
			}
			break;
		case "ArrayPattern":
			for (var o = 0, s = e.elements; o < s.length; o += 1) {
				var c = s[o];
				c && this.checkLValInnerPattern(c, t, n);
			}
			break;
		default: this.checkLValSimple(e, t, n);
	}
}, ly.checkLValInnerPattern = function(e, t, n) {
	switch (t === void 0 && (t = sv), e.type) {
		case "Property":
			this.checkLValInnerPattern(e.value, t, n);
			break;
		case "AssignmentPattern":
			this.checkLValPattern(e.left, t, n);
			break;
		case "RestElement":
			this.checkLValPattern(e.argument, t, n);
			break;
		default: this.checkLValPattern(e, t, n);
	}
};
var uy = function(e, t, n, r, i) {
	this.token = e, this.isExpr = !!t, this.preserveSpace = !!n, this.override = r, this.generator = !!i;
}, X = {
	b_stat: new uy("{", !1),
	b_expr: new uy("{", !0),
	b_tmpl: new uy("${", !1),
	p_stat: new uy("(", !1),
	p_expr: new uy("(", !0),
	q_tmpl: new uy("`", !0, !0, function(e) {
		return e.tryReadTemplateToken();
	}),
	f_stat: new uy("function", !1),
	f_expr: new uy("function", !0),
	f_expr_gen: new uy("function", !0, !1, null, !0),
	f_gen: new uy("function", !1, !1, null, !0)
}, dy = pv.prototype;
dy.initialContext = function() {
	return [X.b_stat];
}, dy.curContext = function() {
	return this.context[this.context.length - 1];
}, dy.braceIsBlock = function(e) {
	var t = this.curContext();
	return t === X.f_expr || t === X.f_stat ? !0 : e === J.colon && (t === X.b_stat || t === X.b_expr) ? !t.isExpr : e === J._return || e === J.name && this.exprAllowed ? s1.test(this.input.slice(this.lastTokEnd, this.start)) : e === J._else || e === J.semi || e === J.eof || e === J.parenR || e === J.arrow ? !0 : e === J.braceL ? t === X.b_stat : e === J._var || e === J._const || e === J.name ? !1 : !this.exprAllowed;
}, dy.inGeneratorContext = function() {
	for (var e = this.context.length - 1; e >= 1; e--) {
		var t = this.context[e];
		if (t.token === "function") return t.generator;
	}
	return !1;
}, dy.updateContext = function(e) {
	var t, n = this.type;
	n.keyword && (e === J.dot || e === J.questionDot) ? this.exprAllowed = !1 : (t = n.updateContext) ? t.call(this, e) : this.exprAllowed = n.beforeExpr;
}, dy.overrideContext = function(e) {
	this.curContext() !== e && (this.context[this.context.length - 1] = e);
}, J.parenR.updateContext = J.braceR.updateContext = function() {
	if (this.context.length === 1) this.exprAllowed = !0;
	else {
		var e = this.context.pop();
		e === X.b_stat && this.curContext().token === "function" && (e = this.context.pop()), this.exprAllowed = !e.isExpr;
	}
}, J.braceL.updateContext = function(e) {
	this.context.push(this.braceIsBlock(e) ? X.b_stat : X.b_expr), this.exprAllowed = !0;
}, J.dollarBraceL.updateContext = function() {
	this.context.push(X.b_tmpl), this.exprAllowed = !0;
}, J.parenL.updateContext = function(e) {
	var t = e === J._if || e === J._for || e === J._with || e === J._while;
	this.context.push(t ? X.p_stat : X.p_expr), this.exprAllowed = !0;
}, J.incDec.updateContext = function() {}, J._function.updateContext = J._class.updateContext = function(e) {
	e.beforeExpr && e !== J._else && (e !== J.semi || this.curContext() === X.p_stat) && !(e === J._return && s1.test(this.input.slice(this.lastTokEnd, this.start))) && (e !== J.colon && e !== J.braceL || this.curContext() !== X.b_stat) ? this.context.push(X.f_expr) : this.context.push(X.f_stat), this.exprAllowed = !1;
}, J.colon.updateContext = function() {
	this.curContext().token === "function" && this.context.pop(), this.exprAllowed = !0;
}, J.backQuote.updateContext = function() {
	this.curContext() === X.q_tmpl ? this.context.pop() : this.context.push(X.q_tmpl), this.exprAllowed = !1;
}, J.star.updateContext = function(e) {
	if (e === J._function) {
		var t = this.context.length - 1;
		this.context[t] === X.f_expr ? this.context[t] = X.f_expr_gen : this.context[t] = X.f_gen;
	}
	this.exprAllowed = !0;
}, J.name.updateContext = function(e) {
	var t = !1;
	this.options.ecmaVersion >= 6 && e !== J.dot && e !== J.questionDot && (this.value === "of" && !this.exprAllowed || this.value === "yield" && this.inGeneratorContext()) && (t = !0), this.exprAllowed = t;
};
var Z = pv.prototype;
Z.checkPropClash = function(e, t, n) {
	if (!(this.options.ecmaVersion >= 9 && e.type === "SpreadElement") && !(this.options.ecmaVersion >= 6 && (e.computed || e.method || e.shorthand))) {
		var r = e.key, i;
		switch (r.type) {
			case "Identifier":
				i = r.name;
				break;
			case "Literal":
				i = String(r.value);
				break;
			default: return;
		}
		var a = e.kind;
		if (this.options.ecmaVersion >= 6) i === "__proto__" && a === "init" && (t.proto && (n ? n.doubleProto < 0 && (n.doubleProto = r.start) : this.raiseRecoverable(r.start, "Redefinition of __proto__ property")), t.proto = !0);
		else {
			i = "$" + i;
			var o = t[i];
			o ? (a === "init" ? this.strict && o.init || o.get || o.set : o.init || o[a]) && this.raiseRecoverable(r.start, "Redefinition of property") : o = t[i] = {
				init: !1,
				get: !1,
				set: !1
			}, o[a] = !0;
		}
	}
}, Z.parseExpression = function(e, t) {
	var n = this;
	return this.catchStackOverflow(function() {
		var r = n.start, i = n.startLoc, a = n.parseMaybeAssign(e, t);
		if (n.type === J.comma) {
			var o = n.startNodeAt(r, i);
			for (o.expressions = [a]; n.eat(J.comma);) o.expressions.push(n.parseMaybeAssign(e, t));
			return n.finishNode(o, "SequenceExpression");
		}
		return a;
	});
}, Z.parseMaybeAssign = function(e, t, n) {
	if (this.isContextual("yield")) {
		if (this.inGenerator) return this.parseYield(e);
		this.exprAllowed = !1;
	}
	var r = !1, i = -1, a = -1, o = -1;
	t ? (i = t.parenthesizedAssign, a = t.trailingComma, o = t.doubleProto, t.parenthesizedAssign = t.trailingComma = -1) : (t = new ey(), r = !0);
	var s = this.start, c = this.startLoc;
	(this.type === J.parenL || this.type === J.name) && (this.potentialArrowAt = this.start, this.potentialArrowInForAwait = e === "await");
	var l = this.parseMaybeConditional(e, t);
	if (n && (l = n.call(this, l, s, c)), this.type.isAssign) {
		var u = this.startNodeAt(s, c);
		return u.operator = this.value, this.type === J.eq && (l = this.toAssignable(l, !1, t)), r || (t.parenthesizedAssign = t.trailingComma = -1, t.shorthandAssign >= l.start && (t.shorthandAssign = -1), t.doubleProto >= l.start && (t.doubleProto = -1)), this.type === J.eq ? this.checkLValPattern(l) : this.checkLValSimple(l), u.left = l, this.next(), u.right = this.parseMaybeAssign(e), o > -1 && (t.doubleProto = o), a > -1 && (t.trailingComma = a), i > -1 && (t.parenthesizedAssign = i), this.finishNode(u, "AssignmentExpression");
	}
	return r && this.checkExpressionErrors(t, !0), i > -1 && (t.parenthesizedAssign = i), a > -1 && (t.trailingComma = a), l;
}, Z.parseMaybeConditional = function(e, t) {
	var n = this.start, r = this.startLoc, i = this.parseExprOps(e, t);
	if (this.checkExpressionErrors(t)) return i;
	if ((i.type !== "ArrowFunctionExpression" || i.start !== n) && this.eat(J.question)) {
		var a = this.startNodeAt(n, r);
		return a.test = i, a.consequent = this.parseMaybeAssign(), this.expect(J.colon), a.alternate = this.parseMaybeAssign(e), this.finishNode(a, "ConditionalExpression");
	}
	return i;
}, Z.parseExprOps = function(e, t) {
	var n = this.start, r = this.startLoc, i = this.parseMaybeUnary(t, !1, !1, e);
	return this.checkExpressionErrors(t) || i.start === n && i.type === "ArrowFunctionExpression" ? i : this.parseExprOp(i, n, r, -1, e);
}, Z.parseExprOp = function(e, t, n, r, i) {
	var a = this.type.binop;
	if (a != null && (!i || this.type !== J._in) && a > r) {
		var o = this.type === J.logicalOR || this.type === J.logicalAND, s = this.type === J.coalesce;
		s && (a = J.logicalAND.binop);
		var c = this.value;
		this.next();
		var l = this.start, u = this.startLoc, d = this.parseExprOp(this.parseMaybeUnary(null, !1, !1, i), l, u, a, i), f = this.buildBinary(t, n, e, d, c, o || s);
		return (o && this.type === J.coalesce || s && (this.type === J.logicalOR || this.type === J.logicalAND)) && this.raiseRecoverable(this.start, "Logical expressions and coalesce expressions cannot be mixed. Wrap either by parentheses"), this.parseExprOp(f, t, n, r, i);
	}
	return e;
}, Z.buildBinary = function(e, t, n, r, i, a) {
	r.type === "PrivateIdentifier" && this.raise(r.start, "Private identifier can only be left side of binary expression");
	var o = this.startNodeAt(e, t);
	return o.left = n, o.operator = i, o.right = r, this.finishNode(o, a ? "LogicalExpression" : "BinaryExpression");
}, Z.parseMaybeUnary = function(e, t, n, r) {
	var i = this.start, a = this.startLoc, o;
	if (this.isContextual("await") && this.canAwait) o = this.parseAwait(r), t = !0;
	else if (this.type.prefix) {
		var s = this.startNode(), c = this.type === J.incDec;
		s.operator = this.value, s.prefix = !0, this.next(), s.argument = this.parseMaybeUnary(null, !0, c, r), this.checkExpressionErrors(e, !0), c ? this.checkLValSimple(s.argument) : this.strict && s.operator === "delete" && fy(s.argument) ? this.raiseRecoverable(s.start, "Deleting local variable in strict mode") : s.operator === "delete" && py(s.argument) ? this.raiseRecoverable(s.start, "Private fields can not be deleted") : t = !0, o = this.finishNode(s, c ? "UpdateExpression" : "UnaryExpression");
	} else if (!t && this.type === J.privateId) (r || this.privateNameStack.length === 0) && this.options.checkPrivateFields && this.unexpected(), o = this.parsePrivateIdent(), this.type !== J._in && this.unexpected();
	else {
		if (o = this.parseExprSubscripts(e, r), this.checkExpressionErrors(e)) return o;
		for (; this.type.postfix && !this.canInsertSemicolon();) {
			var l = this.startNodeAt(i, a);
			l.operator = this.value, l.prefix = !1, l.argument = o, this.checkLValSimple(o), this.next(), o = this.finishNode(l, "UpdateExpression");
		}
	}
	if (!n && (o.type !== "ArrowFunctionExpression" || o.start !== i) && this.eat(J.starstar)) {
		if (t) this.unexpected(this.lastTokStart);
		else return this.buildBinary(i, a, o, this.parseMaybeUnary(null, !1, !1, r), "**", !1);
	} else return o;
};
function fy(e) {
	return e.type === "Identifier" || e.type === "ParenthesizedExpression" && fy(e.expression);
}
function py(e) {
	return e.type === "MemberExpression" && e.property.type === "PrivateIdentifier" || e.type === "ChainExpression" && py(e.expression) || e.type === "ParenthesizedExpression" && py(e.expression);
}
Z.parseExprSubscripts = function(e, t) {
	var n = this.start, r = this.startLoc, i = -1, a = -1;
	e && (i = e.doubleProto, a = e.shorthandAssign, e.doubleProto = e.shorthandAssign = -1);
	var o = this.parseExprAtom(e, t);
	if (o.type === "ArrowFunctionExpression" && this.input.slice(this.lastTokStart, this.lastTokEnd) !== ")") return o;
	var s = this.parseSubscripts(o, n, r, !1, t);
	return e && (s.end > o.end && (this.checkExpressionErrors(e, !0), e.parenthesizedAssign >= s.start && (e.parenthesizedAssign = -1), e.parenthesizedBind >= s.start && (e.parenthesizedBind = -1), e.trailingComma >= s.start && (e.trailingComma = -1)), i > -1 && (e.doubleProto = i), a > -1 && (e.shorthandAssign = a)), s;
}, Z.parseSubscripts = function(e, t, n, r, i) {
	for (var a = this.options.ecmaVersion >= 8 && e.type === "Identifier" && e.name === "async" && this.lastTokEnd === e.end && !this.canInsertSemicolon() && e.end - e.start === 5 && this.potentialArrowAt === e.start, o = !1;;) {
		var s = this.parseSubscript(e, t, n, r, a, o, i);
		if (s.optional && (o = !0), s.end === e.end || s.type === "ArrowFunctionExpression") {
			if (o) {
				var c = this.startNodeAt(t, n);
				c.expression = s, s = this.finishNode(c, "ChainExpression");
			}
			return s;
		}
		e = s, a = !1;
	}
}, Z.shouldParseAsyncArrow = function() {
	return !this.canInsertSemicolon() && this.eat(J.arrow);
}, Z.parseSubscriptAsyncArrow = function(e, t, n, r) {
	return this.parseArrowExpression(this.startNodeAt(e, t), n, !0, r);
}, Z.parseSubscript = function(e, t, n, r, i, a, o) {
	var s = this.options.ecmaVersion >= 11, c = s && this.eat(J.questionDot);
	r && c && this.raise(this.lastTokStart, "Optional chaining cannot appear in the callee of new expressions");
	var l = this.eat(J.bracketL);
	if (l || c && this.type !== J.parenL && this.type !== J.backQuote || this.eat(J.dot)) {
		var u = this.startNodeAt(t, n);
		u.object = e, l ? (u.property = this.parseExpression(), this.expect(J.bracketR)) : u.property = this.type === J.privateId && e.type !== "Super" ? this.parsePrivateIdent() : this.parseIdent(this.options.allowReserved !== "never"), u.computed = !!l, s && (u.optional = c), e = this.finishNode(u, "MemberExpression");
	} else if (!r && this.eat(J.parenL)) {
		var d = new ey(), f = this.yieldPos, p = this.awaitPos, m = this.awaitIdentPos;
		this.yieldPos = 0, this.awaitPos = 0, this.awaitIdentPos = 0;
		var h = this.parseExprList(J.parenR, this.options.ecmaVersion >= 8, !1, d);
		if (i && !c && this.shouldParseAsyncArrow()) return this.checkPatternErrors(d, !1), this.checkYieldAwaitInDefaultParams(), this.awaitIdentPos > 0 && this.raise(this.awaitIdentPos, "Cannot use 'await' as identifier inside an async function"), this.yieldPos = f, this.awaitPos = p, this.awaitIdentPos = m, this.parseSubscriptAsyncArrow(t, n, h, o);
		this.checkExpressionErrors(d, !0), this.yieldPos = f || this.yieldPos, this.awaitPos = p || this.awaitPos, this.awaitIdentPos = m || this.awaitIdentPos;
		var g = this.startNodeAt(t, n);
		g.callee = e, g.arguments = h, s && (g.optional = c), e = this.finishNode(g, "CallExpression");
	} else if (this.type === J.backQuote) {
		(c || a) && this.raise(this.start, "Optional chaining cannot appear in the tag of tagged template expressions");
		var _ = this.startNodeAt(t, n);
		_.tag = e, _.quasi = this.parseTemplate({ isTagged: !0 }), e = this.finishNode(_, "TaggedTemplateExpression");
	}
	return e;
}, Z.parseExprAtom = function(e, t, n) {
	this.type === J.slash && this.readRegexp();
	var r, i = this.potentialArrowAt === this.start;
	switch (this.type) {
		case J._super: return this.allowSuper || this.raise(this.start, "'super' keyword outside a method"), r = this.startNode(), this.next(), this.type === J.parenL && !this.allowDirectSuper && this.raise(r.start, "super() call outside constructor of a subclass"), this.type !== J.dot && this.type !== J.bracketL && this.type !== J.parenL && this.unexpected(), this.finishNode(r, "Super");
		case J._this: return r = this.startNode(), this.next(), this.finishNode(r, "ThisExpression");
		case J.name:
			var a = this.start, o = this.startLoc, s = this.containsEsc, c = this.parseIdent(!1);
			if (this.options.ecmaVersion >= 8 && !s && c.name === "async" && !this.canInsertSemicolon() && this.type === J._function) return this.overrideContext(X.f_expr), this.next(), this.parseFunction(this.startNodeAt(a, o), 0, !1, !0, t);
			if (i && !this.canInsertSemicolon()) {
				if (this.eat(J.arrow)) return this.parseArrowExpression(this.startNodeAt(a, o), [c], !1, t);
				if (this.options.ecmaVersion >= 8 && c.name === "async" && this.type === J.name && !s && (!this.potentialArrowInForAwait || this.value !== "of" || this.containsEsc)) return c = this.parseIdent(!1), (this.canInsertSemicolon() || !this.eat(J.arrow)) && this.unexpected(), this.parseArrowExpression(this.startNodeAt(a, o), [c], !0, t);
			}
			return c;
		case J.regexp:
			var l = this.value;
			return r = this.parseLiteral(l.value), r.regex = {
				pattern: l.pattern,
				flags: l.flags
			}, r;
		case J.num:
		case J.string: return this.parseLiteral(this.value);
		case J._null:
		case J._true:
		case J._false: return r = this.startNode(), r.value = this.type === J._null ? null : this.type === J._true, r.raw = this.type.keyword, this.next(), this.finishNode(r, "Literal");
		case J.parenL:
			var u = this.start, d = this.parseParenAndDistinguishExpression(i, t);
			return e && (e.parenthesizedAssign < 0 && !this.isSimpleAssignTarget(d) && (e.parenthesizedAssign = u), e.parenthesizedBind < 0 && (e.parenthesizedBind = u)), d;
		case J.bracketL: return r = this.startNode(), this.next(), r.elements = this.parseExprList(J.bracketR, !0, !0, e), this.finishNode(r, "ArrayExpression");
		case J.braceL: return this.overrideContext(X.b_expr), this.parseObj(!1, e);
		case J._function: return r = this.startNode(), this.next(), this.parseFunction(r, 0);
		case J._class: return this.parseClass(this.startNode(), !1);
		case J._new: return this.parseNew();
		case J.backQuote: return this.parseTemplate();
		case J._import: return this.options.ecmaVersion >= 11 ? this.parseExprImport(n) : this.unexpected();
		default: return this.parseExprAtomDefault();
	}
}, Z.parseExprAtomDefault = function() {
	this.unexpected();
}, Z.parseExprImport = function(e) {
	var t = this.startNode();
	if (this.containsEsc && this.raiseRecoverable(this.start, "Escape sequence in keyword import"), this.next(), this.type === J.parenL && !e) return this.parseDynamicImport(t);
	if (this.type === J.dot) {
		var n = this.startNodeAt(t.start, t.loc && t.loc.start);
		return n.name = "import", t.meta = this.finishNode(n, "Identifier"), this.parseImportMeta(t);
	}
	this.unexpected();
}, Z.parseDynamicImport = function(e) {
	if (this.next(), e.source = this.parseMaybeAssign(), this.options.ecmaVersion >= 16) this.eat(J.parenR) ? e.options = null : (this.expect(J.comma), this.afterTrailingComma(J.parenR) ? e.options = null : (e.options = this.parseMaybeAssign(), this.eat(J.parenR) || (this.expect(J.comma), this.afterTrailingComma(J.parenR) || this.unexpected())));
	else if (!this.eat(J.parenR)) {
		var t = this.start;
		this.eat(J.comma) && this.eat(J.parenR) ? this.raiseRecoverable(t, "Trailing comma is not allowed in import()") : this.unexpected(t);
	}
	return this.finishNode(e, "ImportExpression");
}, Z.parseImportMeta = function(e) {
	this.next();
	var t = this.containsEsc;
	return e.property = this.parseIdent(!0), e.property.name !== "meta" && this.raiseRecoverable(e.property.start, "The only valid meta property for import is 'import.meta'"), t && this.raiseRecoverable(e.start, "'import.meta' must not contain escaped characters"), this.options.sourceType !== "module" && !this.options.allowImportExportEverywhere && this.raiseRecoverable(e.start, "Cannot use 'import.meta' outside a module"), this.finishNode(e, "MetaProperty");
}, Z.parseLiteral = function(e) {
	var t = this.startNode();
	return t.value = e, t.raw = this.input.slice(this.start, this.end), t.raw.charCodeAt(t.raw.length - 1) === 110 && (t.bigint = t.value == null ? t.raw.slice(0, -1).replace(/_/g, "") : t.value.toString()), this.next(), this.finishNode(t, "Literal");
}, Z.parseParenExpression = function() {
	this.expect(J.parenL);
	var e = this.parseExpression();
	return this.expect(J.parenR), e;
}, Z.shouldParseArrow = function(e) {
	return !this.canInsertSemicolon();
}, Z.parseParenAndDistinguishExpression = function(e, t) {
	var n = this.start, r = this.startLoc, i, a = this.options.ecmaVersion >= 8;
	if (this.options.ecmaVersion >= 6) {
		this.next();
		var o = this.start, s = this.startLoc, c = [], l = !0, u = !1, d = new ey(), f = this.yieldPos, p = this.awaitPos, m;
		for (this.yieldPos = 0, this.awaitPos = 0; this.type !== J.parenR;) {
			if (l ? l = !1 : this.expect(J.comma), a && this.afterTrailingComma(J.parenR, !0)) {
				u = !0;
				break;
			}
			if (this.type === J.ellipsis) {
				m = this.start, c.push(this.parseParenItem(this.parseRestBinding())), this.type === J.comma && this.raiseRecoverable(this.start, "Comma is not permitted after the rest element");
				break;
			}
			c.push(this.parseMaybeAssign(!1, d, this.parseParenItem));
		}
		var h = this.lastTokEnd, g = this.lastTokEndLoc;
		if (this.expect(J.parenR), e && this.shouldParseArrow(c) && this.eat(J.arrow)) return this.checkPatternErrors(d, !1), this.checkYieldAwaitInDefaultParams(), this.yieldPos = f, this.awaitPos = p, this.parseParenArrowList(n, r, c, t);
		(!c.length || u) && this.unexpected(this.lastTokStart), m && this.unexpected(m), this.checkExpressionErrors(d, !0), this.yieldPos = f || this.yieldPos, this.awaitPos = p || this.awaitPos, c.length > 1 ? (i = this.startNodeAt(o, s), i.expressions = c, this.finishNodeAt(i, "SequenceExpression", h, g)) : i = c[0];
	} else i = this.parseParenExpression();
	if (this.options.preserveParens) {
		var _ = this.startNodeAt(n, r);
		return _.expression = i, this.finishNode(_, "ParenthesizedExpression");
	}
	return i;
}, Z.parseParenItem = function(e) {
	return e;
}, Z.parseParenArrowList = function(e, t, n, r) {
	return this.parseArrowExpression(this.startNodeAt(e, t), n, !1, r);
};
var my = [];
Z.parseNew = function() {
	this.containsEsc && this.raiseRecoverable(this.start, "Escape sequence in keyword new");
	var e = this.startNode();
	if (this.next(), this.options.ecmaVersion >= 6 && this.type === J.dot) {
		var t = this.startNodeAt(e.start, e.loc && e.loc.start);
		t.name = "new", e.meta = this.finishNode(t, "Identifier"), this.next();
		var n = this.containsEsc;
		return e.property = this.parseIdent(!0), e.property.name !== "target" && this.raiseRecoverable(e.property.start, "The only valid meta property for new is 'new.target'"), n && this.raiseRecoverable(e.start, "'new.target' must not contain escaped characters"), this.allowNewDotTarget || this.raiseRecoverable(e.start, "'new.target' can only be used in functions and class static block"), this.finishNode(e, "MetaProperty");
	}
	var r = this.start, i = this.startLoc;
	return e.callee = this.parseSubscripts(this.parseExprAtom(null, !1, !0), r, i, !0, !1), e.callee.type === "Super" && this.raiseRecoverable(r, "Invalid use of 'super'"), e.arguments = this.eat(J.parenL) ? this.parseExprList(J.parenR, this.options.ecmaVersion >= 8, !1) : my, this.finishNode(e, "NewExpression");
}, Z.parseTemplateElement = function(e) {
	var t = e.isTagged, n = this.startNode();
	return this.type === J.invalidTemplate ? (t || this.raiseRecoverable(this.start, "Bad escape sequence in untagged template literal"), n.value = {
		raw: this.value.replace(/\r\n?/g, "\n"),
		cooked: null
	}) : n.value = {
		raw: this.input.slice(this.start, this.end).replace(/\r\n?/g, "\n"),
		cooked: this.value
	}, this.next(), n.tail = this.type === J.backQuote, this.finishNode(n, "TemplateElement");
}, Z.parseTemplate = function(e) {
	e === void 0 && (e = {});
	var t = e.isTagged;
	t === void 0 && (t = !1);
	var n = this.startNode();
	this.next(), n.expressions = [];
	var r = this.parseTemplateElement({ isTagged: t });
	for (n.quasis = [r]; !r.tail;) this.type === J.eof && this.raise(this.pos, "Unterminated template literal"), this.expect(J.dollarBraceL), n.expressions.push(this.parseExpression()), this.expect(J.braceR), n.quasis.push(r = this.parseTemplateElement({ isTagged: t }));
	return this.next(), this.finishNode(n, "TemplateLiteral");
}, Z.isAsyncProp = function(e) {
	return !e.computed && e.key.type === "Identifier" && e.key.name === "async" && (this.type === J.name || this.type === J.num || this.type === J.string || this.type === J.bracketL || this.type.keyword || this.options.ecmaVersion >= 9 && this.type === J.star) && !s1.test(this.input.slice(this.lastTokEnd, this.start));
}, Z.parseObj = function(e, t) {
	var n = this.startNode(), r = !0, i = {};
	for (n.properties = [], this.next(); !this.eat(J.braceR);) {
		if (r) r = !1;
		else if (this.expect(J.comma), this.options.ecmaVersion >= 5 && this.afterTrailingComma(J.braceR)) break;
		var a = this.parseProperty(e, t);
		e || this.checkPropClash(a, i, t), n.properties.push(a);
	}
	return this.finishNode(n, e ? "ObjectPattern" : "ObjectExpression");
}, Z.parseProperty = function(e, t) {
	var n = this.startNode(), r, i, a, o;
	if (this.options.ecmaVersion >= 9 && this.eat(J.ellipsis)) return e ? (n.argument = this.parseIdent(!1), this.type === J.comma && this.raiseRecoverable(this.start, "Comma is not permitted after the rest element"), this.finishNode(n, "RestElement")) : (n.argument = this.parseMaybeAssign(!1, t), this.type === J.comma && t && t.trailingComma < 0 && (t.trailingComma = this.start), this.finishNode(n, "SpreadElement"));
	this.options.ecmaVersion >= 6 && (n.method = !1, n.shorthand = !1, (e || t) && (a = this.start, o = this.startLoc), e || (r = this.eat(J.star)));
	var s = this.containsEsc;
	return this.parsePropertyName(n), !e && !s && this.options.ecmaVersion >= 8 && !r && this.isAsyncProp(n) ? (i = !0, r = this.options.ecmaVersion >= 9 && this.eat(J.star), this.parsePropertyName(n)) : i = !1, this.parsePropertyValue(n, e, r, i, a, o, t, s), this.finishNode(n, "Property");
}, Z.parseGetterSetter = function(e) {
	var t = e.key.name;
	this.parsePropertyName(e), e.value = this.parseMethod(!1), e.kind = t;
	var n = e.kind === "get" ? 0 : 1;
	if (e.value.params.length !== n) {
		var r = e.value.start;
		e.kind === "get" ? this.raiseRecoverable(r, "getter should have no params") : this.raiseRecoverable(r, "setter should have exactly one param");
	} else e.kind === "set" && e.value.params[0].type === "RestElement" && this.raiseRecoverable(e.value.params[0].start, "Setter cannot use rest params");
}, Z.parsePropertyValue = function(e, t, n, r, i, a, o, s) {
	(n || r) && this.type === J.colon && this.unexpected(), this.eat(J.colon) ? (e.value = t ? this.parseMaybeDefault(this.start, this.startLoc) : this.parseMaybeAssign(!1, o), e.kind = "init") : this.options.ecmaVersion >= 6 && this.type === J.parenL ? (t && this.unexpected(), e.method = !0, e.value = this.parseMethod(n, r), e.kind = "init") : !t && !s && this.options.ecmaVersion >= 5 && !e.computed && e.key.type === "Identifier" && (e.key.name === "get" || e.key.name === "set") && this.type !== J.comma && this.type !== J.braceR && this.type !== J.eq ? ((n || r) && this.unexpected(), this.parseGetterSetter(e)) : this.options.ecmaVersion >= 6 && !e.computed && e.key.type === "Identifier" ? ((n || r) && this.unexpected(), this.checkUnreserved(e.key), e.key.name === "await" && !this.awaitIdentPos && (this.awaitIdentPos = i), t ? e.value = this.parseMaybeDefault(i, a, this.copyNode(e.key)) : this.type === J.eq && o ? (o.shorthandAssign < 0 && (o.shorthandAssign = this.start), e.value = this.parseMaybeDefault(i, a, this.copyNode(e.key))) : e.value = this.copyNode(e.key), e.kind = "init", e.shorthand = !0) : this.unexpected();
}, Z.parsePropertyName = function(e) {
	if (this.options.ecmaVersion >= 6) {
		if (this.eat(J.bracketL)) return e.computed = !0, e.key = this.parseMaybeAssign(), this.expect(J.bracketR), e.key;
		e.computed = !1;
	}
	return e.key = this.type === J.num || this.type === J.string ? this.parseExprAtom() : this.parseIdent(this.options.allowReserved !== "never");
}, Z.initFunction = function(e) {
	e.id = null, this.options.ecmaVersion >= 6 && (e.generator = e.expression = !1), this.options.ecmaVersion >= 8 && (e.async = !1);
}, Z.parseMethod = function(e, t, n) {
	var r = this.startNode(), i = this.yieldPos, a = this.awaitPos, o = this.awaitIdentPos;
	return this.initFunction(r), this.options.ecmaVersion >= 6 && (r.generator = e), this.options.ecmaVersion >= 8 && (r.async = !!t), this.yieldPos = 0, this.awaitPos = 0, this.awaitIdentPos = 0, this.enterScope(ov(t, r.generator) | ev | (n ? tv : 0)), this.expect(J.parenL), r.params = this.parseBindingList(J.parenR, !1, this.options.ecmaVersion >= 8), this.checkYieldAwaitInDefaultParams(), this.parseFunctionBody(r, !1, !0, !1), this.yieldPos = i, this.awaitPos = a, this.awaitIdentPos = o, this.finishNode(r, "FunctionExpression");
}, Z.parseArrowExpression = function(e, t, n, r) {
	var i = this.yieldPos, a = this.awaitPos, o = this.awaitIdentPos;
	return this.enterScope(ov(n, !1) | g0), this.initFunction(e), this.options.ecmaVersion >= 8 && (e.async = !!n), this.yieldPos = 0, this.awaitPos = 0, this.awaitIdentPos = 0, e.params = this.toAssignableList(t, !0), this.parseFunctionBody(e, !0, !1, r), this.yieldPos = i, this.awaitPos = a, this.awaitIdentPos = o, this.finishNode(e, "ArrowFunctionExpression");
}, Z.parseFunctionBody = function(e, t, n, r) {
	var i = t && this.type !== J.braceL, a = this.strict, o = !1;
	if (i) e.body = this.parseMaybeAssign(r), e.expression = !0, this.checkParams(e, !1);
	else {
		var s = this.options.ecmaVersion >= 7 && !this.isSimpleParamList(e.params);
		(!a || s) && (o = this.strictDirective(this.end)) && s && this.raiseRecoverable(e.start, "Illegal 'use strict' directive in function with non-simple parameter list");
		var c = this.labels;
		this.labels = [], o && (this.strict = !0), this.checkParams(e, !a && !o && !t && !n && this.isSimpleParamList(e.params)), this.strict && e.id && this.checkLValSimple(e.id, fv), e.body = this.parseBlock(!1, void 0, o && !a), e.expression = !1, this.adaptDirectivePrologue(e.body.body), this.labels = c;
	}
	this.exitScope();
}, Z.isSimpleParamList = function(e) {
	for (var t = 0, n = e; t < n.length; t += 1) if (n[t].type !== "Identifier") return !1;
	return !0;
}, Z.checkParams = function(e, t) {
	for (var n = Object.create(null), r = 0, i = e.params; r < i.length; r += 1) {
		var a = i[r];
		this.checkLValInnerPattern(a, cv, t ? null : n);
	}
}, Z.parseExprList = function(e, t, n, r) {
	for (var i = [], a = !0; !this.eat(e);) {
		if (a) a = !1;
		else if (this.expect(J.comma), t && this.afterTrailingComma(e)) break;
		var o = void 0;
		n && this.type === J.comma ? o = null : this.type === J.ellipsis ? (o = this.parseSpread(r), r && this.type === J.comma && r.trailingComma < 0 && (r.trailingComma = this.start)) : o = this.parseMaybeAssign(!1, r), i.push(o);
	}
	return i;
}, Z.checkUnreserved = function(e) {
	var t = e.start, n = e.end, r = e.name;
	this.inGenerator && r === "yield" && this.raiseRecoverable(t, "Cannot use 'yield' as identifier inside a generator"), this.inAsync && r === "await" && this.raiseRecoverable(t, "Cannot use 'await' as identifier inside an async function");
	var i = r === "arguments" && (t !== this.statementStart || this.type !== J.colon);
	!(this.currentThisScope().flags & av) && i && this.raiseRecoverable(t, "Cannot use 'arguments' in class field initializer"), this.inClassStaticBlock && (i || r === "await") && this.raise(t, "Cannot use " + r + " in class static initialization block"), this.keywords.test(r) && this.raise(t, "Unexpected keyword '" + r + "'"), this.options.ecmaVersion < 6 && this.input.slice(t, n).indexOf("\\") !== -1 || (this.strict ? this.reservedWordsStrict : this.reservedWords).test(r) && (!this.inAsync && r === "await" && this.raiseRecoverable(t, "Cannot use keyword 'await' outside an async function"), this.raiseRecoverable(t, "The keyword '" + r + "' is reserved"));
}, Z.parseIdent = function(e) {
	var t = this.parseIdentNode();
	return this.next(!!e), this.finishNode(t, "Identifier"), e || (this.checkUnreserved(t), t.name === "await" && !this.awaitIdentPos && (this.awaitIdentPos = t.start)), t;
}, Z.parseIdentNode = function() {
	var e = this.startNode();
	return this.type === J.name ? e.name = this.value : this.type.keyword ? (e.name = this.type.keyword, e.name !== "class" && e.name !== "function" || this.lastTokEnd === this.lastTokStart + 1 && this.input.charCodeAt(this.lastTokStart) === 46 || this.lastTokEnd === this.lastTokStart + 2 && this.input.slice(this.lastTokStart, this.lastTokEnd) === "?." || this.context.pop(), this.type = J.name) : this.unexpected(), e;
}, Z.parsePrivateIdent = function() {
	var e = this.startNode();
	return this.type === J.privateId ? e.name = this.value : this.unexpected(), this.next(), this.finishNode(e, "PrivateIdentifier"), this.options.checkPrivateFields && (this.privateNameStack.length === 0 ? this.raise(e.start, "Private field '#" + e.name + "' must be declared in an enclosing class") : this.privateNameStack[this.privateNameStack.length - 1].used.push(e)), e;
}, Z.parseYield = function(e) {
	this.yieldPos ||= this.start;
	var t = this.startNode();
	return this.next(), this.type === J.semi || this.canInsertSemicolon() || this.type !== J.star && !this.type.startsExpr ? (t.delegate = !1, t.argument = null) : (t.delegate = this.eat(J.star), t.argument = this.parseMaybeAssign(e)), this.finishNode(t, "YieldExpression");
}, Z.parseAwait = function(e) {
	this.awaitPos ||= this.start;
	var t = this.startNode();
	return this.next(), t.argument = this.parseMaybeUnary(null, !0, !1, e), this.finishNode(t, "AwaitExpression");
};
var hy = pv.prototype;
hy.raise = function(e, t) {
	var n = c0(this.input, e);
	t += " (" + n.line + ":" + n.column + ")", this.sourceFile && (t += " in " + this.sourceFile);
	var r = SyntaxError(t);
	throw r.pos = e, r.loc = n, r.raisedAt = this.pos, r;
}, hy.raiseRecoverable = hy.raise, hy.curPosition = function() {
	if (this.options.locations) return new o0(this.curLine, this.pos - this.lineStart);
};
var gy = pv.prototype, _y = function(e) {
	this.flags = e, this.var = [], this.lexical = [], this.functions = [];
};
gy.enterScope = function(e) {
	this.scopeStack.push(new _y(e));
}, gy.exitScope = function() {
	this.scopeStack.pop();
}, gy.treatFunctionsAsVarInScope = function(e) {
	return e.flags & p0 || !this.inModule && e.flags & f0;
}, gy.declareName = function(e, t, n) {
	var r = !1;
	if (t === lv) {
		var i = this.currentScope();
		r = i.lexical.indexOf(e) > -1 || i.functions.indexOf(e) > -1 || i.var.indexOf(e) > -1, i.lexical.push(e), this.inModule && i.flags & f0 && delete this.undefinedExports[e];
	} else if (t === dv) this.currentScope().lexical.push(e);
	else if (t === uv) {
		var a = this.currentScope();
		r = this.treatFunctionsAsVar ? a.lexical.indexOf(e) > -1 : a.lexical.indexOf(e) > -1 || a.var.indexOf(e) > -1, a.functions.push(e);
	} else for (var o = this.scopeStack.length - 1; o >= 0; --o) {
		var s = this.scopeStack[o];
		if (s.lexical.indexOf(e) > -1 && !(s.flags & _0 && s.lexical[0] === e) || !this.treatFunctionsAsVarInScope(s) && s.functions.indexOf(e) > -1) {
			r = !0;
			break;
		}
		if (s.var.push(e), this.inModule && s.flags & f0 && delete this.undefinedExports[e], s.flags & av) break;
	}
	r && this.raiseRecoverable(n, "Identifier '" + e + "' has already been declared");
}, gy.checkLocalExport = function(e) {
	this.scopeStack[0].lexical.indexOf(e.name) === -1 && this.scopeStack[0].var.indexOf(e.name) === -1 && (this.undefinedExports[e.name] = e);
}, gy.currentScope = function() {
	return this.scopeStack[this.scopeStack.length - 1];
}, gy.currentVarScope = function() {
	for (var e = this.scopeStack.length - 1;; e--) {
		var t = this.scopeStack[e];
		if (t.flags & (av | rv | nv)) return t;
	}
}, gy.currentThisScope = function() {
	for (var e = this.scopeStack.length - 1;; e--) {
		var t = this.scopeStack[e];
		if (t.flags & (av | rv | nv) && !(t.flags & g0)) return t;
	}
};
var e2 = function(e, t, n) {
	this.type = "", this.start = t, this.end = 0, e.options.locations && (this.loc = new s0(e, n)), e.options.directSourceFile && (this.sourceFile = e.options.directSourceFile), e.options.ranges && (this.range = [t, 0]);
}, t2 = pv.prototype;
t2.startNode = function() {
	return new e2(this, this.start, this.startLoc);
}, t2.startNodeAt = function(e, t) {
	return new e2(this, e, t);
};
function n2(e, t, n, r) {
	return e.type = t, e.end = n, this.options.locations && (e.loc.end = r), this.options.ranges && (e.range[1] = n), e;
}
t2.finishNode = function(e, t) {
	return n2.call(this, e, t, this.lastTokEnd, this.lastTokEndLoc);
}, t2.finishNodeAt = function(e, t, n, r) {
	return n2.call(this, e, t, n, r);
}, t2.copyNode = function(e) {
	var t = new e2(this, e.start, this.startLoc);
	for (var n in e) t[n] = e[n];
	return t;
};
var r2 = "ASCII ASCII_Hex_Digit AHex Alphabetic Alpha Any Assigned Bidi_Control Bidi_C Bidi_Mirrored Bidi_M Case_Ignorable CI Cased Changes_When_Casefolded CWCF Changes_When_Casemapped CWCM Changes_When_Lowercased CWL Changes_When_NFKC_Casefolded CWKCF Changes_When_Titlecased CWT Changes_When_Uppercased CWU Dash Default_Ignorable_Code_Point DI Deprecated Dep Diacritic Dia Emoji Emoji_Component Emoji_Modifier Emoji_Modifier_Base Emoji_Presentation Extender Ext Grapheme_Base Gr_Base Grapheme_Extend Gr_Ext Hex_Digit Hex IDS_Binary_Operator IDSB IDS_Trinary_Operator IDST ID_Continue IDC ID_Start IDS Ideographic Ideo Join_Control Join_C Logical_Order_Exception LOE Lowercase Lower Math Noncharacter_Code_Point NChar Pattern_Syntax Pat_Syn Pattern_White_Space Pat_WS Quotation_Mark QMark Radical Regional_Indicator RI Sentence_Terminal STerm Soft_Dotted SD Terminal_Punctuation Term Unified_Ideograph UIdeo Uppercase Upper Variation_Selector VS White_Space space XID_Continue XIDC XID_Start XIDS", i2 = r2 + " Extended_Pictographic", a2 = i2, o2 = a2 + " EBase EComp EMod EPres ExtPict", s2 = o2, c2 = {
	9: r2,
	10: i2,
	11: a2,
	12: o2,
	13: s2,
	14: s2
}, l2 = {
	9: "",
	10: "",
	11: "",
	12: "",
	13: "",
	14: "Basic_Emoji Emoji_Keycap_Sequence RGI_Emoji_Modifier_Sequence RGI_Emoji_Flag_Sequence RGI_Emoji_Tag_Sequence RGI_Emoji_ZWJ_Sequence RGI_Emoji"
}, u2 = "Cased_Letter LC Close_Punctuation Pe Connector_Punctuation Pc Control Cc cntrl Currency_Symbol Sc Dash_Punctuation Pd Decimal_Number Nd digit Enclosing_Mark Me Final_Punctuation Pf Format Cf Initial_Punctuation Pi Letter L Letter_Number Nl Line_Separator Zl Lowercase_Letter Ll Mark M Combining_Mark Math_Symbol Sm Modifier_Letter Lm Modifier_Symbol Sk Nonspacing_Mark Mn Number N Open_Punctuation Ps Other C Other_Letter Lo Other_Number No Other_Punctuation Po Other_Symbol So Paragraph_Separator Zp Private_Use Co Punctuation P punct Separator Z Space_Separator Zs Spacing_Mark Mc Surrogate Cs Symbol S Titlecase_Letter Lt Unassigned Cn Uppercase_Letter Lu", d2 = "Adlam Adlm Ahom Anatolian_Hieroglyphs Hluw Arabic Arab Armenian Armn Avestan Avst Balinese Bali Bamum Bamu Bassa_Vah Bass Batak Batk Bengali Beng Bhaiksuki Bhks Bopomofo Bopo Brahmi Brah Braille Brai Buginese Bugi Buhid Buhd Canadian_Aboriginal Cans Carian Cari Caucasian_Albanian Aghb Chakma Cakm Cham Cham Cherokee Cher Common Zyyy Coptic Copt Qaac Cuneiform Xsux Cypriot Cprt Cyrillic Cyrl Deseret Dsrt Devanagari Deva Duployan Dupl Egyptian_Hieroglyphs Egyp Elbasan Elba Ethiopic Ethi Georgian Geor Glagolitic Glag Gothic Goth Grantha Gran Greek Grek Gujarati Gujr Gurmukhi Guru Han Hani Hangul Hang Hanunoo Hano Hatran Hatr Hebrew Hebr Hiragana Hira Imperial_Aramaic Armi Inherited Zinh Qaai Inscriptional_Pahlavi Phli Inscriptional_Parthian Prti Javanese Java Kaithi Kthi Kannada Knda Katakana Kana Kayah_Li Kali Kharoshthi Khar Khmer Khmr Khojki Khoj Khudawadi Sind Lao Laoo Latin Latn Lepcha Lepc Limbu Limb Linear_A Lina Linear_B Linb Lisu Lisu Lycian Lyci Lydian Lydi Mahajani Mahj Malayalam Mlym Mandaic Mand Manichaean Mani Marchen Marc Masaram_Gondi Gonm Meetei_Mayek Mtei Mende_Kikakui Mend Meroitic_Cursive Merc Meroitic_Hieroglyphs Mero Miao Plrd Modi Mongolian Mong Mro Mroo Multani Mult Myanmar Mymr Nabataean Nbat New_Tai_Lue Talu Newa Newa Nko Nkoo Nushu Nshu Ogham Ogam Ol_Chiki Olck Old_Hungarian Hung Old_Italic Ital Old_North_Arabian Narb Old_Permic Perm Old_Persian Xpeo Old_South_Arabian Sarb Old_Turkic Orkh Oriya Orya Osage Osge Osmanya Osma Pahawh_Hmong Hmng Palmyrene Palm Pau_Cin_Hau Pauc Phags_Pa Phag Phoenician Phnx Psalter_Pahlavi Phlp Rejang Rjng Runic Runr Samaritan Samr Saurashtra Saur Sharada Shrd Shavian Shaw Siddham Sidd SignWriting Sgnw Sinhala Sinh Sora_Sompeng Sora Soyombo Soyo Sundanese Sund Syloti_Nagri Sylo Syriac Syrc Tagalog Tglg Tagbanwa Tagb Tai_Le Tale Tai_Tham Lana Tai_Viet Tavt Takri Takr Tamil Taml Tangut Tang Telugu Telu Thaana Thaa Thai Thai Tibetan Tibt Tifinagh Tfng Tirhuta Tirh Ugaritic Ugar Vai Vaii Warang_Citi Wara Yi Yiii Zanabazar_Square Zanb", f2 = d2 + " Dogra Dogr Gunjala_Gondi Gong Hanifi_Rohingya Rohg Makasar Maka Medefaidrin Medf Old_Sogdian Sogo Sogdian Sogd", p2 = f2 + " Elymaic Elym Nandinagari Nand Nyiakeng_Puachue_Hmong Hmnp Wancho Wcho", m2 = p2 + " Chorasmian Chrs Diak Dives_Akuru Khitan_Small_Script Kits Yezi Yezidi", h2 = m2 + " Cypro_Minoan Cpmn Old_Uyghur Ougr Tangsa Tnsa Toto Vithkuqi Vith", g2 = {
	9: d2,
	10: f2,
	11: p2,
	12: m2,
	13: h2,
	14: h2 + " Berf Beria_Erfe Gara Garay Gukh Gurung_Khema Hrkt Katakana_Or_Hiragana Kawi Kirat_Rai Krai Nag_Mundari Nagm Ol_Onal Onao Sidetic Sidt Sunu Sunuwar Tai_Yo Tayo Todhri Todr Tolong_Siki Tols Tulu_Tigalari Tutg Unknown Zzzz"
}, _2 = {};
function e4(e) {
	var t = _2[e] = {
		binary: r0(c2[e] + " " + u2),
		binaryOfStrings: r0(l2[e]),
		nonBinary: {
			General_Category: r0(u2),
			Script: r0(g2[e])
		}
	};
	t.nonBinary.Script_Extensions = t.nonBinary.Script, t.nonBinary.gc = t.nonBinary.General_Category, t.nonBinary.sc = t.nonBinary.Script, t.nonBinary.scx = t.nonBinary.Script_Extensions;
}
for (var t4 = 0, n4 = [
	9,
	10,
	11,
	12,
	13,
	14
]; t4 < n4.length; t4 += 1) e4(n4[t4]);
var Q = pv.prototype, r4 = function(e, t) {
	this.parent = e, this.mark = null;
};
r4.prototype.separatedFrom = function(e) {
	for (var t = this; t; t = t.parent) t.mark = this;
	for (var n = e; n; n = n.parent) if (n.mark === this) return n !== e && n !== this;
	return e !== this;
};
var i4 = function(e) {
	this.parser = e, this.validFlags = "gim" + (e.options.ecmaVersion >= 6 ? "uy" : "") + (e.options.ecmaVersion >= 9 ? "s" : "") + (e.options.ecmaVersion >= 13 ? "d" : "") + (e.options.ecmaVersion >= 15 ? "v" : ""), this.unicodeProperties = _2[e.options.ecmaVersion >= 14 ? 14 : e.options.ecmaVersion], this.source = "", this.flags = "", this.start = 0, this.switchU = !1, this.switchV = !1, this.switchN = !1, this.pos = 0, this.lastIntValue = 0, this.lastStringValue = "", this.lastAssertionIsQuantifiable = !1, this.numCapturingParens = 0, this.maxBackReference = 0, this.groupNames = Object.create(null), this.backReferenceNames = [], this.branchID = null;
};
i4.prototype.reset = function(e, t, n) {
	var r = n.indexOf("v") !== -1, i = n.indexOf("u") !== -1;
	this.start = e | 0, this.source = t + "", this.flags = n, r && this.parser.options.ecmaVersion >= 15 ? (this.switchU = !0, this.switchV = !0, this.switchN = !0) : (this.switchU = i && this.parser.options.ecmaVersion >= 6, this.switchV = !1, this.switchN = i && this.parser.options.ecmaVersion >= 9);
}, i4.prototype.raise = function(e) {
	this.parser.raiseRecoverable(this.start, "Invalid regular expression: /" + this.source + "/: " + e);
}, i4.prototype.at = function(e, t) {
	t === void 0 && (t = !1);
	var n = this.source, r = n.length;
	if (e >= r) return -1;
	var i = n.charCodeAt(e);
	if (!(t || this.switchU) || i <= 55295 || i >= 57344 || e + 1 >= r) return i;
	var a = n.charCodeAt(e + 1);
	return a >= 56320 && a <= 57343 ? (i << 10) + a - 56613888 : i;
}, i4.prototype.nextIndex = function(e, t) {
	t === void 0 && (t = !1);
	var n = this.source, r = n.length;
	if (e >= r) return r;
	var i = n.charCodeAt(e), a;
	return !(t || this.switchU) || i <= 55295 || i >= 57344 || e + 1 >= r || (a = n.charCodeAt(e + 1)) < 56320 || a > 57343 ? e + 1 : e + 2;
}, i4.prototype.current = function(e) {
	return e === void 0 && (e = !1), this.at(this.pos, e);
}, i4.prototype.lookahead = function(e) {
	return e === void 0 && (e = !1), this.at(this.nextIndex(this.pos, e), e);
}, i4.prototype.advance = function(e) {
	e === void 0 && (e = !1), this.pos = this.nextIndex(this.pos, e);
}, i4.prototype.eat = function(e, t) {
	return t === void 0 && (t = !1), this.current(t) === e && (this.advance(t), !0);
}, i4.prototype.eatChars = function(e, t) {
	t === void 0 && (t = !1);
	for (var n = this.pos, r = 0, i = e; r < i.length; r += 1) {
		var a = i[r], o = this.at(n, t);
		if (o === -1 || o !== a) return !1;
		n = this.nextIndex(n, t);
	}
	return this.pos = n, !0;
}, Q.validateRegExpFlags = function(e) {
	for (var t = e.validFlags, n = e.flags, r = !1, i = !1, a = 0; a < n.length; a++) {
		var o = n.charAt(a);
		t.indexOf(o) === -1 && this.raise(e.start, "Invalid regular expression flag"), n.indexOf(o, a + 1) > -1 && this.raise(e.start, "Duplicate regular expression flag"), o === "u" && (r = !0), o === "v" && (i = !0);
	}
	this.options.ecmaVersion >= 15 && r && i && this.raise(e.start, "Invalid regular expression flag");
}, Q.validateRegExpPattern = function(e) {
	this.regexp_pattern(e), !e.switchN && this.options.ecmaVersion >= 9 && function(e) {
		for (var t in e) return !0;
		return !1;
	}(e.groupNames) && (e.switchN = !0, this.regexp_pattern(e));
}, Q.regexp_pattern = function(e) {
	e.pos = 0, e.lastIntValue = 0, e.lastStringValue = "", e.lastAssertionIsQuantifiable = !1, e.numCapturingParens = 0, e.maxBackReference = 0, e.groupNames = Object.create(null), e.backReferenceNames.length = 0, e.branchID = null, this.regexp_disjunction(e), e.pos !== e.source.length && (e.eat(41) && e.raise("Unmatched ')'"), e.eat(93) || e.eat(125)) && e.raise("Lone quantifier brackets"), e.maxBackReference > e.numCapturingParens && e.raise("Invalid escape");
	for (var t = 0, n = e.backReferenceNames; t < n.length; t += 1) {
		var r = n[t];
		e.groupNames[r] || e.raise("Invalid named capture referenced");
	}
}, Q.regexp_disjunction = function(e) {
	var t = this.options.ecmaVersion >= 16;
	for (t && (e.branchID = new r4(e.branchID)), this.regexp_alternative(e); e.eat(124);) t && (e.branchID = new r4(e.branchID.parent)), this.regexp_alternative(e);
	t && (e.branchID = e.branchID.parent), this.regexp_eatQuantifier(e, !0) && e.raise("Nothing to repeat"), e.eat(123) && e.raise("Lone quantifier brackets");
}, Q.regexp_alternative = function(e) {
	for (; e.pos < e.source.length && this.regexp_eatTerm(e););
}, Q.regexp_eatTerm = function(e) {
	return this.regexp_eatAssertion(e) ? (e.lastAssertionIsQuantifiable && this.regexp_eatQuantifier(e) && e.switchU && e.raise("Invalid quantifier"), !0) : (e.switchU ? this.regexp_eatAtom(e) : this.regexp_eatExtendedAtom(e)) ? (this.regexp_eatQuantifier(e), !0) : !1;
}, Q.regexp_eatAssertion = function(e) {
	var t = e.pos;
	if (e.lastAssertionIsQuantifiable = !1, e.eat(94) || e.eat(36)) return !0;
	if (e.eat(92)) {
		if (e.eat(66) || e.eat(98)) return !0;
		e.pos = t;
	}
	if (e.eat(40) && e.eat(63)) {
		var n = !1;
		if (this.options.ecmaVersion >= 9 && (n = e.eat(60)), e.eat(61) || e.eat(33)) return this.regexp_disjunction(e), e.eat(41) || e.raise("Unterminated group"), e.lastAssertionIsQuantifiable = !n, !0;
	}
	return e.pos = t, !1;
}, Q.regexp_eatQuantifier = function(e, t) {
	return t === void 0 && (t = !1), this.regexp_eatQuantifierPrefix(e, t) ? (e.eat(63), !0) : !1;
}, Q.regexp_eatQuantifierPrefix = function(e, t) {
	return e.eat(42) || e.eat(43) || e.eat(63) || this.regexp_eatBracedQuantifier(e, t);
}, Q.regexp_eatBracedQuantifier = function(e, t) {
	var n = e.pos;
	if (e.eat(123)) {
		var r = 0, i = -1;
		if (this.regexp_eatDecimalDigits(e) && (r = e.lastIntValue, e.eat(44) && this.regexp_eatDecimalDigits(e) && (i = e.lastIntValue), e.eat(125))) return i !== -1 && i < r && !t && e.raise("numbers out of order in {} quantifier"), !0;
		e.switchU && !t && e.raise("Incomplete quantifier"), e.pos = n;
	}
	return !1;
}, Q.regexp_eatAtom = function(e) {
	return this.regexp_eatPatternCharacters(e) || e.eat(46) || this.regexp_eatReverseSolidusAtomEscape(e) || this.regexp_eatCharacterClass(e) || this.regexp_eatUncapturingGroup(e) || this.regexp_eatCapturingGroup(e);
}, Q.regexp_eatReverseSolidusAtomEscape = function(e) {
	var t = e.pos;
	if (e.eat(92)) {
		if (this.regexp_eatAtomEscape(e)) return !0;
		e.pos = t;
	}
	return !1;
}, Q.regexp_eatUncapturingGroup = function(e) {
	var t = e.pos;
	if (e.eat(40)) {
		if (e.eat(63)) {
			if (this.options.ecmaVersion >= 16) {
				var n = this.regexp_eatModifiers(e), r = e.eat(45);
				if (n || r) {
					for (var i = 0; i < n.length; i++) {
						var a = n.charAt(i);
						n.indexOf(a, i + 1) > -1 && e.raise("Duplicate regular expression modifiers");
					}
					if (r) {
						var o = this.regexp_eatModifiers(e);
						!n && !o && e.current() === 58 && e.raise("Invalid regular expression modifiers");
						for (var s = 0; s < o.length; s++) {
							var c = o.charAt(s);
							(o.indexOf(c, s + 1) > -1 || n.indexOf(c) > -1) && e.raise("Duplicate regular expression modifiers");
						}
					}
				}
			}
			if (e.eat(58)) {
				if (this.regexp_disjunction(e), e.eat(41)) return !0;
				e.raise("Unterminated group");
			}
		}
		e.pos = t;
	}
	return !1;
}, Q.regexp_eatCapturingGroup = function(e) {
	if (e.eat(40)) {
		if (this.options.ecmaVersion >= 9 ? this.regexp_groupSpecifier(e) : e.current() === 63 && e.raise("Invalid group"), this.regexp_disjunction(e), e.eat(41)) return e.numCapturingParens += 1, !0;
		e.raise("Unterminated group");
	}
	return !1;
}, Q.regexp_eatModifiers = function(e) {
	for (var t = "", n = 0; (n = e.current()) !== -1 && a4(n);) t += i0(n), e.advance();
	return t;
};
function a4(e) {
	return e === 105 || e === 109 || e === 115;
}
Q.regexp_eatExtendedAtom = function(e) {
	return e.eat(46) || this.regexp_eatReverseSolidusAtomEscape(e) || this.regexp_eatCharacterClass(e) || this.regexp_eatUncapturingGroup(e) || this.regexp_eatCapturingGroup(e) || this.regexp_eatInvalidBracedQuantifier(e) || this.regexp_eatExtendedPatternCharacter(e);
}, Q.regexp_eatInvalidBracedQuantifier = function(e) {
	return this.regexp_eatBracedQuantifier(e, !0) && e.raise("Nothing to repeat"), !1;
}, Q.regexp_eatSyntaxCharacter = function(e) {
	var t = e.current();
	return o4(t) ? (e.lastIntValue = t, e.advance(), !0) : !1;
};
function o4(e) {
	return e === 36 || e >= 40 && e <= 43 || e === 46 || e === 63 || e >= 91 && e <= 94 || e >= 123 && e <= 125;
}
Q.regexp_eatPatternCharacters = function(e) {
	for (var t = e.pos, n = 0; (n = e.current()) !== -1 && !o4(n);) e.advance();
	return e.pos !== t;
}, Q.regexp_eatExtendedPatternCharacter = function(e) {
	var t = e.current();
	return t !== -1 && t !== 36 && !(t >= 40 && t <= 43) && t !== 46 && t !== 63 && t !== 91 && t !== 94 && t !== 124 && (e.advance(), !0);
}, Q.regexp_groupSpecifier = function(e) {
	if (e.eat(63)) {
		this.regexp_eatGroupName(e) || e.raise("Invalid group");
		var t = this.options.ecmaVersion >= 16, n = e.groupNames[e.lastStringValue];
		if (n) {
			if (t) for (var r = 0, i = n; r < i.length; r += 1) i[r].separatedFrom(e.branchID) || e.raise("Duplicate capture group name");
			else e.raise("Duplicate capture group name");
		}
		t ? (n || (e.groupNames[e.lastStringValue] = [])).push(e.branchID) : e.groupNames[e.lastStringValue] = !0;
	}
}, Q.regexp_eatGroupName = function(e) {
	if (e.lastStringValue = "", e.eat(60)) {
		if (this.regexp_eatRegExpIdentifierName(e) && e.eat(62)) return !0;
		e.raise("Invalid capture group name");
	}
	return !1;
}, Q.regexp_eatRegExpIdentifierName = function(e) {
	if (e.lastStringValue = "", this.regexp_eatRegExpIdentifierStart(e)) {
		for (e.lastStringValue += i0(e.lastIntValue); this.regexp_eatRegExpIdentifierPart(e);) e.lastStringValue += i0(e.lastIntValue);
		return !0;
	}
	return !1;
}, Q.regexp_eatRegExpIdentifierStart = function(e) {
	var t, n = e.pos, r = this.options.ecmaVersion >= 11, i = e.current(r);
	return e.advance(r), i === 92 && this.regexp_eatRegExpUnicodeEscapeSequence(e, r) && (i = e.lastIntValue), t = i, __(t, !0) || t === 36 || t === 95 ? (e.lastIntValue = i, !0) : (e.pos = n, !1);
}, Q.regexp_eatRegExpIdentifierPart = function(e) {
	var t, n = e.pos, r = this.options.ecmaVersion >= 11, i = e.current(r);
	return e.advance(r), i === 92 && this.regexp_eatRegExpUnicodeEscapeSequence(e, r) && (i = e.lastIntValue), t = i, e1(t, !0) || t === 36 || t === 95 || t === 8204 || t === 8205 ? (e.lastIntValue = i, !0) : (e.pos = n, !1);
}, Q.regexp_eatAtomEscape = function(e) {
	return this.regexp_eatBackReference(e) || this.regexp_eatCharacterClassEscape(e) || this.regexp_eatCharacterEscape(e) || e.switchN && this.regexp_eatKGroupName(e) ? !0 : (e.switchU && (e.current() === 99 && e.raise("Invalid unicode escape"), e.raise("Invalid escape")), !1);
}, Q.regexp_eatBackReference = function(e) {
	var t = e.pos;
	if (this.regexp_eatDecimalEscape(e)) {
		var n = e.lastIntValue;
		if (e.switchU) return n > e.maxBackReference && (e.maxBackReference = n), !0;
		if (n <= e.numCapturingParens) return !0;
		e.pos = t;
	}
	return !1;
}, Q.regexp_eatKGroupName = function(e) {
	if (e.eat(107)) {
		if (this.regexp_eatGroupName(e)) return e.backReferenceNames.push(e.lastStringValue), !0;
		e.raise("Invalid named reference");
	}
	return !1;
}, Q.regexp_eatCharacterEscape = function(e) {
	return this.regexp_eatControlEscape(e) || this.regexp_eatCControlLetter(e) || this.regexp_eatZero(e) || this.regexp_eatHexEscapeSequence(e) || this.regexp_eatRegExpUnicodeEscapeSequence(e, !1) || !e.switchU && this.regexp_eatLegacyOctalEscapeSequence(e) || this.regexp_eatIdentityEscape(e);
}, Q.regexp_eatCControlLetter = function(e) {
	var t = e.pos;
	if (e.eat(99)) {
		if (this.regexp_eatControlLetter(e)) return !0;
		e.pos = t;
	}
	return !1;
}, Q.regexp_eatZero = function(e) {
	return e.current() === 48 && !h4(e.lookahead()) && (e.lastIntValue = 0, e.advance(), !0);
}, Q.regexp_eatControlEscape = function(e) {
	var t = e.current();
	return t === 116 ? (e.lastIntValue = 9, e.advance(), !0) : t === 110 ? (e.lastIntValue = 10, e.advance(), !0) : t === 118 ? (e.lastIntValue = 11, e.advance(), !0) : t === 102 ? (e.lastIntValue = 12, e.advance(), !0) : t === 114 && (e.lastIntValue = 13, e.advance(), !0);
}, Q.regexp_eatControlLetter = function(e) {
	var t = e.current();
	return s4(t) ? (e.lastIntValue = t % 32, e.advance(), !0) : !1;
};
function s4(e) {
	return e >= 65 && e <= 90 || e >= 97 && e <= 122;
}
Q.regexp_eatRegExpUnicodeEscapeSequence = function(e, t) {
	t === void 0 && (t = !1);
	var n = e.pos, r = t || e.switchU;
	if (e.eat(117)) {
		if (this.regexp_eatFixedHexDigits(e, 4)) {
			var i = e.lastIntValue;
			if (r && i >= 55296 && i <= 56319) {
				var a = e.pos;
				if (e.eat(92) && e.eat(117) && this.regexp_eatFixedHexDigits(e, 4)) {
					var o = e.lastIntValue;
					if (o >= 56320 && o <= 57343) return e.lastIntValue = (i - 55296) * 1024 + (o - 56320) + 65536, !0;
				}
				e.pos = a, e.lastIntValue = i;
			}
			return !0;
		}
		if (r && e.eat(123) && this.regexp_eatHexDigits(e) && e.eat(125) && function(e) {
			return e >= 0 && e <= 1114111;
		}(e.lastIntValue)) return !0;
		r && e.raise("Invalid unicode escape"), e.pos = n;
	}
	return !1;
}, Q.regexp_eatIdentityEscape = function(e) {
	if (e.switchU) return this.regexp_eatSyntaxCharacter(e) ? !0 : e.eat(47) ? (e.lastIntValue = 47, !0) : !1;
	var t = e.current();
	return t !== 99 && (!e.switchN || t !== 107) && (e.lastIntValue = t, e.advance(), !0);
}, Q.regexp_eatDecimalEscape = function(e) {
	e.lastIntValue = 0;
	var t = e.current();
	if (t >= 49 && t <= 57) {
		do
			e.lastIntValue = 10 * e.lastIntValue + (t - 48), e.advance();
		while ((t = e.current()) >= 48 && t <= 57);
		return !0;
	}
	return !1;
};
var c4 = 0, l4 = 1, u4 = 2;
Q.regexp_eatCharacterClassEscape = function(e) {
	var t = e.current();
	if (t === 100 || t === 68 || t === 115 || t === 83 || t === 119 || t === 87) return e.lastIntValue = -1, e.advance(), l4;
	var n = !1;
	if (e.switchU && this.options.ecmaVersion >= 9 && ((n = t === 80) || t === 112)) {
		e.lastIntValue = -1, e.advance();
		var r;
		if (e.eat(123) && (r = this.regexp_eatUnicodePropertyValueExpression(e)) && e.eat(125)) return n && r === u4 && e.raise("Invalid property name"), r;
		e.raise("Invalid property name");
	}
	return c4;
}, Q.regexp_eatUnicodePropertyValueExpression = function(e) {
	var t = e.pos;
	if (this.regexp_eatUnicodePropertyName(e) && e.eat(61)) {
		var n = e.lastStringValue;
		if (this.regexp_eatUnicodePropertyValue(e)) {
			var r = e.lastStringValue;
			return this.regexp_validateUnicodePropertyNameAndValue(e, n, r), l4;
		}
	}
	if (e.pos = t, this.regexp_eatLoneUnicodePropertyNameOrValue(e)) {
		var i = e.lastStringValue;
		return this.regexp_validateUnicodePropertyNameOrValue(e, i);
	}
	return c4;
}, Q.regexp_validateUnicodePropertyNameAndValue = function(e, t, n) {
	e0(e.unicodeProperties.nonBinary, t) || e.raise("Invalid property name"), e.unicodeProperties.nonBinary[t].test(n) || e.raise("Invalid property value");
}, Q.regexp_validateUnicodePropertyNameOrValue = function(e, t) {
	if (e.unicodeProperties.binary.test(t)) return l4;
	if (e.switchV && e.unicodeProperties.binaryOfStrings.test(t)) return u4;
	e.raise("Invalid property name");
}, Q.regexp_eatUnicodePropertyName = function(e) {
	var t = 0;
	for (e.lastStringValue = ""; d4(t = e.current());) e.lastStringValue += i0(t), e.advance();
	return e.lastStringValue !== "";
};
function d4(e) {
	return s4(e) || e === 95;
}
Q.regexp_eatUnicodePropertyValue = function(e) {
	var t = 0;
	for (e.lastStringValue = ""; f4(t = e.current());) e.lastStringValue += i0(t), e.advance();
	return e.lastStringValue !== "";
};
function f4(e) {
	return d4(e) || h4(e);
}
Q.regexp_eatLoneUnicodePropertyNameOrValue = function(e) {
	return this.regexp_eatUnicodePropertyValue(e);
}, Q.regexp_eatCharacterClass = function(e) {
	if (e.eat(91)) {
		var t = e.eat(94), n = this.regexp_classContents(e);
		return e.eat(93) || e.raise("Unterminated character class"), t && n === u4 && e.raise("Negated character class may contain strings"), !0;
	}
	return !1;
}, Q.regexp_classContents = function(e) {
	return e.current() === 93 ? l4 : e.switchV ? this.regexp_classSetExpression(e) : (this.regexp_nonEmptyClassRanges(e), l4);
}, Q.regexp_nonEmptyClassRanges = function(e) {
	for (; this.regexp_eatClassAtom(e);) {
		var t = e.lastIntValue;
		if (e.eat(45) && this.regexp_eatClassAtom(e)) {
			var n = e.lastIntValue;
			e.switchU && (t === -1 || n === -1) && e.raise("Invalid character class"), t !== -1 && n !== -1 && t > n && e.raise("Range out of order in character class");
		}
	}
}, Q.regexp_eatClassAtom = function(e) {
	var t = e.pos;
	if (e.eat(92)) {
		if (this.regexp_eatClassEscape(e)) return !0;
		if (e.switchU) {
			var n = e.current();
			(n === 99 || e3(n)) && e.raise("Invalid class escape"), e.raise("Invalid escape");
		}
		e.pos = t;
	}
	var r = e.current();
	return r !== 93 && (e.lastIntValue = r, e.advance(), !0);
}, Q.regexp_eatClassEscape = function(e) {
	var t = e.pos;
	if (e.eat(98)) return e.lastIntValue = 8, !0;
	if (e.switchU && e.eat(45)) return e.lastIntValue = 45, !0;
	if (!e.switchU && e.eat(99)) {
		if (this.regexp_eatClassControlLetter(e)) return !0;
		e.pos = t;
	}
	return this.regexp_eatCharacterClassEscape(e) || this.regexp_eatCharacterEscape(e);
}, Q.regexp_classSetExpression = function(e) {
	var t = l4, n;
	if (!this.regexp_eatClassSetRange(e)) {
		if (n = this.regexp_eatClassSetOperand(e)) {
			n === u4 && (t = u4);
			for (var r = e.pos; e.eatChars([38, 38]);) e.current() !== 38 && (n = this.regexp_eatClassSetOperand(e)) ? n !== u4 && (t = l4) : e.raise("Invalid character in character class");
			if (r !== e.pos) return t;
			for (; e.eatChars([45, 45]);) this.regexp_eatClassSetOperand(e) || e.raise("Invalid character in character class");
			if (r !== e.pos) return t;
		} else e.raise("Invalid character in character class");
	}
	for (;;) if (!this.regexp_eatClassSetRange(e)) {
		if (!(n = this.regexp_eatClassSetOperand(e))) return t;
		n === u4 && (t = u4);
	}
}, Q.regexp_eatClassSetRange = function(e) {
	var t = e.pos;
	if (this.regexp_eatClassSetCharacter(e)) {
		var n = e.lastIntValue;
		if (e.eat(45) && this.regexp_eatClassSetCharacter(e)) {
			var r = e.lastIntValue;
			return n !== -1 && r !== -1 && n > r && e.raise("Range out of order in character class"), !0;
		}
		e.pos = t;
	}
	return !1;
}, Q.regexp_eatClassSetOperand = function(e) {
	return this.regexp_eatClassSetCharacter(e) ? l4 : this.regexp_eatClassStringDisjunction(e) || this.regexp_eatNestedClass(e);
}, Q.regexp_eatNestedClass = function(e) {
	var t = e.pos;
	if (e.eat(91)) {
		var n = e.eat(94), r = this.regexp_classContents(e);
		if (e.eat(93)) return n && r === u4 && e.raise("Negated character class may contain strings"), r;
		e.pos = t;
	}
	if (e.eat(92)) {
		var i = this.regexp_eatCharacterClassEscape(e);
		if (i) return i;
		e.pos = t;
	}
	return null;
}, Q.regexp_eatClassStringDisjunction = function(e) {
	var t = e.pos;
	if (e.eatChars([92, 113])) {
		if (e.eat(123)) {
			var n = this.regexp_classStringDisjunctionContents(e);
			if (e.eat(125)) return n;
		} else e.raise("Invalid escape");
		e.pos = t;
	}
	return null;
}, Q.regexp_classStringDisjunctionContents = function(e) {
	for (var t = this.regexp_classString(e); e.eat(124);) this.regexp_classString(e) === u4 && (t = u4);
	return t;
}, Q.regexp_classString = function(e) {
	for (var t = 0; this.regexp_eatClassSetCharacter(e);) t++;
	return t === 1 ? l4 : u4;
}, Q.regexp_eatClassSetCharacter = function(e) {
	var t = e.pos;
	if (e.eat(92)) return this.regexp_eatCharacterEscape(e) || this.regexp_eatClassSetReservedPunctuator(e) ? !0 : e.eat(98) ? (e.lastIntValue = 8, !0) : (e.pos = t, !1);
	var n = e.current();
	return n < 0 || n === e.lookahead() && p4(n) || n === 40 || n === 41 || n === 45 || n === 47 || n >= 91 && n <= 93 || n >= 123 && n <= 125 ? !1 : (e.advance(), e.lastIntValue = n, !0);
};
function p4(e) {
	return e === 33 || e >= 35 && e <= 38 || e >= 42 && e <= 44 || e === 46 || e >= 58 && e <= 64 || e === 94 || e === 96 || e === 126;
}
Q.regexp_eatClassSetReservedPunctuator = function(e) {
	var t = e.current();
	return m4(t) ? (e.lastIntValue = t, e.advance(), !0) : !1;
};
function m4(e) {
	return e === 33 || e === 35 || e === 37 || e === 38 || e === 44 || e === 45 || e >= 58 && e <= 62 || e === 64 || e === 96 || e === 126;
}
Q.regexp_eatClassControlLetter = function(e) {
	var t = e.current();
	return h4(t) || t === 95 ? (e.lastIntValue = t % 32, e.advance(), !0) : !1;
}, Q.regexp_eatHexEscapeSequence = function(e) {
	var t = e.pos;
	if (e.eat(120)) {
		if (this.regexp_eatFixedHexDigits(e, 2)) return !0;
		e.switchU && e.raise("Invalid escape"), e.pos = t;
	}
	return !1;
}, Q.regexp_eatDecimalDigits = function(e) {
	var t = e.pos, n = 0;
	for (e.lastIntValue = 0; h4(n = e.current());) e.lastIntValue = 10 * e.lastIntValue + (n - 48), e.advance();
	return e.pos !== t;
};
function h4(e) {
	return e >= 48 && e <= 57;
}
Q.regexp_eatHexDigits = function(e) {
	var t = e.pos, n = 0;
	for (e.lastIntValue = 0; g4(n = e.current());) e.lastIntValue = 16 * e.lastIntValue + _4(n), e.advance();
	return e.pos !== t;
};
function g4(e) {
	return e >= 48 && e <= 57 || e >= 65 && e <= 70 || e >= 97 && e <= 102;
}
function _4(e) {
	return e >= 65 && e <= 70 ? 10 + (e - 65) : e >= 97 && e <= 102 ? 10 + (e - 97) : e - 48;
}
Q.regexp_eatLegacyOctalEscapeSequence = function(e) {
	if (this.regexp_eatOctalDigit(e)) {
		var t = e.lastIntValue;
		if (this.regexp_eatOctalDigit(e)) {
			var n = e.lastIntValue;
			e.lastIntValue = t <= 3 && this.regexp_eatOctalDigit(e) ? t * 64 + n * 8 + e.lastIntValue : t * 8 + n;
		} else e.lastIntValue = t;
		return !0;
	}
	return !1;
}, Q.regexp_eatOctalDigit = function(e) {
	var t = e.current();
	return e3(t) ? (e.lastIntValue = t - 48, e.advance(), !0) : (e.lastIntValue = 0, !1);
};
function e3(e) {
	return e >= 48 && e <= 55;
}
Q.regexp_eatFixedHexDigits = function(e, t) {
	var n = e.pos;
	e.lastIntValue = 0;
	for (var r = 0; r < t; ++r) {
		var i = e.current();
		if (!g4(i)) return e.pos = n, !1;
		e.lastIntValue = 16 * e.lastIntValue + _4(i), e.advance();
	}
	return !0;
};
var t3 = function(e) {
	this.type = e.type, this.value = e.value, this.start = e.start, this.end = e.end, e.options.locations && (this.loc = new s0(e, e.startLoc, e.endLoc)), e.options.ranges && (this.range = [e.start, e.end]);
}, $ = pv.prototype;
$.next = function(e) {
	!e && this.type.keyword && this.containsEsc && this.raiseRecoverable(this.start, "Escape sequence in keyword " + this.type.keyword), this.options.onToken && this.options.onToken(new t3(this)), this.lastTokEnd = this.end, this.lastTokStart = this.start, this.lastTokEndLoc = this.endLoc, this.lastTokStartLoc = this.startLoc, this.nextToken();
}, $.getToken = function() {
	return this.next(), new t3(this);
}, typeof Symbol < "u" && ($[Symbol.iterator] = function() {
	var e = this;
	return { next: function() {
		var t = e.getToken();
		return {
			done: t.type === J.eof,
			value: t
		};
	} };
}), $.nextToken = function() {
	var e = this.curContext();
	if (e && e.preserveSpace || this.skipSpace(), this.start = this.pos, this.options.locations && (this.startLoc = this.curPosition()), this.pos >= this.input.length) return this.finishToken(J.eof);
	if (e.override) return e.override(this);
	this.readToken(this.fullCharCodeAtPos());
}, $.readToken = function(e) {
	return __(e, this.options.ecmaVersion >= 6) || e === 92 ? this.readWord() : this.getTokenFromCode(e);
}, $.fullCharCodeAt = function(e) {
	var t = this.input.charCodeAt(e);
	if (t <= 55295 || t >= 56320) return t;
	var n = this.input.charCodeAt(e + 1);
	return n <= 56319 || n >= 57344 ? t : (t << 10) + n - 56613888;
}, $.fullCharCodeAtPos = function() {
	return this.fullCharCodeAt(this.pos);
}, $.skipBlockComment = function() {
	var e = this.options.onComment && this.curPosition(), t = this.pos, n = this.input.indexOf("*/", this.pos += 2);
	if (n === -1 && this.raise(this.pos - 2, "Unterminated comment"), this.pos = n + 2, this.options.locations) for (var r = void 0, i = t; (r = u1(this.input, i, this.pos)) > -1;) ++this.curLine, i = this.lineStart = r;
	this.options.onComment && this.options.onComment(!0, this.input.slice(t + 2, n), t, this.pos, e, this.curPosition());
}, $.skipLineComment = function(e) {
	for (var t = this.pos, n = this.options.onComment && this.curPosition(), r = this.input.charCodeAt(this.pos += e); this.pos < this.input.length && !l1(r);) r = this.input.charCodeAt(++this.pos);
	this.options.onComment && this.options.onComment(!1, this.input.slice(t + e, this.pos), t, this.pos, n, this.curPosition());
}, $.skipSpace = function() {
	e: for (; this.pos < this.input.length;) {
		var e = this.input.charCodeAt(this.pos);
		switch (e) {
			case 32:
			case 160:
				++this.pos;
				break;
			case 13: this.input.charCodeAt(this.pos + 1) === 10 && ++this.pos;
			case 10:
			case 8232:
			case 8233:
				++this.pos, this.options.locations && (++this.curLine, this.lineStart = this.pos);
				break;
			case 47:
				switch (this.input.charCodeAt(this.pos + 1)) {
					case 42:
						this.skipBlockComment();
						break;
					case 47:
						this.skipLineComment(2);
						break;
					default: break e;
				}
				break;
			default: if (e > 8 && e < 14 || e >= 5760 && d1.test(String.fromCharCode(e))) ++this.pos;
			else break e;
		}
	}
}, $.finishToken = function(e, t) {
	this.end = this.pos, this.options.locations && (this.endLoc = this.curPosition());
	var n = this.type;
	this.type = e, this.value = t, this.updateContext(n);
}, $.readToken_dot = function() {
	var e = this.input.charCodeAt(this.pos + 1);
	if (e >= 48 && e <= 57) return this.readNumber(!0);
	var t = this.input.charCodeAt(this.pos + 2);
	return this.options.ecmaVersion >= 6 && e === 46 && t === 46 ? (this.pos += 3, this.finishToken(J.ellipsis)) : (++this.pos, this.finishToken(J.dot));
}, $.readToken_slash = function() {
	var e = this.input.charCodeAt(this.pos + 1);
	return this.exprAllowed ? (++this.pos, this.readRegexp()) : e === 61 ? this.finishOp(J.assign, 2) : this.finishOp(J.slash, 1);
}, $.readToken_mult_modulo_exp = function(e) {
	var t = this.input.charCodeAt(this.pos + 1), n = 1, r = e === 42 ? J.star : J.modulo;
	return this.options.ecmaVersion >= 7 && e === 42 && t === 42 && (++n, r = J.starstar, t = this.input.charCodeAt(this.pos + 2)), t === 61 ? this.finishOp(J.assign, n + 1) : this.finishOp(r, n);
}, $.readToken_pipe_amp = function(e) {
	var t = this.input.charCodeAt(this.pos + 1);
	return t === e ? this.options.ecmaVersion >= 12 && this.input.charCodeAt(this.pos + 2) === 61 ? this.finishOp(J.assign, 3) : this.finishOp(e === 124 ? J.logicalOR : J.logicalAND, 2) : t === 61 ? this.finishOp(J.assign, 2) : this.finishOp(e === 124 ? J.bitwiseOR : J.bitwiseAND, 1);
}, $.readToken_caret = function() {
	return this.input.charCodeAt(this.pos + 1) === 61 ? this.finishOp(J.assign, 2) : this.finishOp(J.bitwiseXOR, 1);
}, $.readToken_plus_min = function(e) {
	var t = this.input.charCodeAt(this.pos + 1);
	return t === e ? t === 45 && !this.inModule && this.input.charCodeAt(this.pos + 2) === 62 && (this.lastTokEnd === 0 || s1.test(this.input.slice(this.lastTokEnd, this.pos))) ? (this.skipLineComment(3), this.skipSpace(), this.nextToken()) : this.finishOp(J.incDec, 2) : t === 61 ? this.finishOp(J.assign, 2) : this.finishOp(J.plusMin, 1);
}, $.readToken_lt_gt = function(e) {
	var t = this.input.charCodeAt(this.pos + 1), n = 1;
	return t === e ? (n = e === 62 && this.input.charCodeAt(this.pos + 2) === 62 ? 3 : 2, this.input.charCodeAt(this.pos + n) === 61 ? this.finishOp(J.assign, n + 1) : this.finishOp(J.bitShift, n)) : t === 33 && e === 60 && !this.inModule && this.input.charCodeAt(this.pos + 2) === 45 && this.input.charCodeAt(this.pos + 3) === 45 ? (this.skipLineComment(4), this.skipSpace(), this.nextToken()) : (t === 61 && (n = 2), this.finishOp(J.relational, n));
}, $.readToken_eq_excl = function(e) {
	var t = this.input.charCodeAt(this.pos + 1);
	return t === 61 ? this.finishOp(J.equality, this.input.charCodeAt(this.pos + 2) === 61 ? 3 : 2) : e === 61 && t === 62 && this.options.ecmaVersion >= 6 ? (this.pos += 2, this.finishToken(J.arrow)) : this.finishOp(e === 61 ? J.eq : J.prefix, 1);
}, $.readToken_question = function() {
	var e = this.options.ecmaVersion;
	if (e >= 11) {
		var t = this.input.charCodeAt(this.pos + 1);
		if (t === 46) {
			var n = this.input.charCodeAt(this.pos + 2);
			if (n < 48 || n > 57) return this.finishOp(J.questionDot, 2);
		}
		if (t === 63) return e >= 12 && this.input.charCodeAt(this.pos + 2) === 61 ? this.finishOp(J.assign, 3) : this.finishOp(J.coalesce, 2);
	}
	return this.finishOp(J.question, 1);
}, $.readToken_numberSign = function() {
	var e = this.options.ecmaVersion, t = 35;
	if (e >= 13 && this.pos < this.input.length - 1 && (++this.pos, t = this.fullCharCodeAtPos(), __(t, !0) || t === 92)) return this.finishToken(J.privateId, this.readWord1());
	this.raise(this.pos, "Unexpected character '" + i0(t) + "'");
}, $.getTokenFromCode = function(e) {
	switch (e) {
		case 46: return this.readToken_dot();
		case 40: return ++this.pos, this.finishToken(J.parenL);
		case 41: return ++this.pos, this.finishToken(J.parenR);
		case 59: return ++this.pos, this.finishToken(J.semi);
		case 44: return ++this.pos, this.finishToken(J.comma);
		case 91: return ++this.pos, this.finishToken(J.bracketL);
		case 93: return ++this.pos, this.finishToken(J.bracketR);
		case 123: return ++this.pos, this.finishToken(J.braceL);
		case 125: return ++this.pos, this.finishToken(J.braceR);
		case 58: return ++this.pos, this.finishToken(J.colon);
		case 96:
			if (this.options.ecmaVersion < 6) break;
			return ++this.pos, this.finishToken(J.backQuote);
		case 48:
			var t = this.input.charCodeAt(this.pos + 1);
			if (t === 120 || t === 88) return this.readRadixNumber(16);
			if (this.options.ecmaVersion >= 6) {
				if (t === 111 || t === 79) return this.readRadixNumber(8);
				if (t === 98 || t === 66) return this.readRadixNumber(2);
			}
		case 49:
		case 50:
		case 51:
		case 52:
		case 53:
		case 54:
		case 55:
		case 56:
		case 57: return this.readNumber(!1);
		case 34:
		case 39: return this.readString(e);
		case 47: return this.readToken_slash();
		case 37:
		case 42: return this.readToken_mult_modulo_exp(e);
		case 124:
		case 38: return this.readToken_pipe_amp(e);
		case 94: return this.readToken_caret();
		case 43:
		case 45: return this.readToken_plus_min(e);
		case 60:
		case 62: return this.readToken_lt_gt(e);
		case 61:
		case 33: return this.readToken_eq_excl(e);
		case 63: return this.readToken_question();
		case 126: return this.finishOp(J.prefix, 1);
		case 35: return this.readToken_numberSign();
	}
	this.raise(this.pos, "Unexpected character '" + i0(e) + "'");
}, $.finishOp = function(e, t) {
	var n = this.input.slice(this.pos, this.pos + t);
	return this.pos += t, this.finishToken(e, n);
}, $.readRegexp = function() {
	for (var e, t, n = this.pos;;) {
		this.pos >= this.input.length && this.raise(n, "Unterminated regular expression");
		var r = this.input.charAt(this.pos);
		if (s1.test(r) && this.raise(n, "Unterminated regular expression"), e) e = !1;
		else {
			if (r === "[") t = !0;
			else if (r === "]" && t) t = !1;
			else if (r === "/" && !t) break;
			e = r === "\\";
		}
		++this.pos;
	}
	var i = this.input.slice(n, this.pos);
	++this.pos;
	var a = this.pos, o = this.readWord1();
	this.containsEsc && this.unexpected(a);
	var s = this.regexpState ||= new i4(this);
	s.reset(n, i, o), this.validateRegExpFlags(s), this.validateRegExpPattern(s);
	var c = null;
	try {
		c = new RegExp(i, o);
	} catch {}
	return this.finishToken(J.regexp, {
		pattern: i,
		flags: o,
		value: c
	});
}, $.readInt = function(e, t, n) {
	for (var r = this.options.ecmaVersion >= 12 && t === void 0, i = n && this.input.charCodeAt(this.pos) === 48, a = this.pos, o = 0, s = 0, c = 0, l = t ?? 1e400; c < l; ++c, ++this.pos) {
		var u = this.input.charCodeAt(this.pos), d = void 0;
		if (r && u === 95) i && this.raiseRecoverable(this.pos, "Numeric separator is not allowed in legacy octal numeric literals"), s === 95 && this.raiseRecoverable(this.pos, "Numeric separator must be exactly one underscore"), c === 0 && this.raiseRecoverable(this.pos, "Numeric separator is not allowed at the first of digits"), s = u;
		else {
			if ((d = u >= 97 ? u - 97 + 10 : u >= 65 ? u - 65 + 10 : u >= 48 && u <= 57 ? u - 48 : 1e400) >= e) break;
			s = u, o = o * e + d;
		}
	}
	return r && s === 95 && this.raiseRecoverable(this.pos - 1, "Numeric separator is not allowed at the last of digits"), this.pos === a || t != null && this.pos - a !== t ? null : o;
};
function n3(e) {
	return typeof BigInt == "function" ? BigInt(e.replace(/_/g, "")) : null;
}
$.readRadixNumber = function(e) {
	var t = this.pos;
	this.pos += 2;
	var n = this.readInt(e);
	return n ?? this.raise(this.start + 2, "Expected number in radix " + e), this.options.ecmaVersion >= 11 && this.input.charCodeAt(this.pos) === 110 ? (n = n3(this.input.slice(t, this.pos)), ++this.pos) : __(this.fullCharCodeAtPos()) && this.raise(this.pos, "Identifier directly after number"), this.finishToken(J.num, n);
}, $.readNumber = function(e) {
	var t = this.pos;
	!e && this.readInt(10, void 0, !0) === null && this.raise(t, "Invalid number");
	var n = this.pos - t >= 2 && this.input.charCodeAt(t) === 48;
	n && this.strict && this.raise(t, "Invalid number");
	var r = this.input.charCodeAt(this.pos);
	if (!n && !e && this.options.ecmaVersion >= 11 && r === 110) {
		var i = n3(this.input.slice(t, this.pos));
		return ++this.pos, __(this.fullCharCodeAtPos()) && this.raise(this.pos, "Identifier directly after number"), this.finishToken(J.num, i);
	}
	n && /[89]/.test(this.input.slice(t, this.pos)) && (n = !1), r === 46 && !n && (++this.pos, this.readInt(10), r = this.input.charCodeAt(this.pos)), r !== 69 && r !== 101 || n || (((r = this.input.charCodeAt(++this.pos)) === 43 || r === 45) && ++this.pos, this.readInt(10) === null && this.raise(t, "Invalid number")), __(this.fullCharCodeAtPos()) && this.raise(this.pos, "Identifier directly after number");
	var a = function(e, t) {
		return t ? parseInt(e, 8) : parseFloat(e.replace(/_/g, ""));
	}(this.input.slice(t, this.pos), n);
	return this.finishToken(J.num, a);
}, $.readCodePoint = function() {
	var e = this.input.charCodeAt(this.pos), t;
	if (e === 123) {
		this.options.ecmaVersion < 6 && this.unexpected();
		var n = ++this.pos;
		t = this.readHexChar(this.input.indexOf("}", this.pos) - this.pos), ++this.pos, t > 1114111 && this.invalidStringToken(n, "Code point out of bounds");
	} else t = this.readHexChar(4);
	return t;
}, $.readString = function(e) {
	for (var t = "", n = ++this.pos;;) {
		this.pos >= this.input.length && this.raise(this.start, "Unterminated string constant");
		var r = this.input.charCodeAt(this.pos);
		if (r === e) break;
		r === 92 ? (t += this.input.slice(n, this.pos), t += this.readEscapedChar(!1), n = this.pos) : r === 8232 || r === 8233 ? (this.options.ecmaVersion < 10 && this.raise(this.start, "Unterminated string constant"), ++this.pos, this.options.locations && (this.curLine++, this.lineStart = this.pos)) : (l1(r) && this.raise(this.start, "Unterminated string constant"), ++this.pos);
	}
	return t += this.input.slice(n, this.pos++), this.finishToken(J.string, t);
};
var r3 = {};
$.tryReadTemplateToken = function() {
	this.inTemplateElement = !0;
	try {
		this.readTmplToken();
	} catch (e) {
		if (e === r3) this.readInvalidTemplateToken();
		else throw e;
	}
	this.inTemplateElement = !1;
}, $.invalidStringToken = function(e, t) {
	if (this.inTemplateElement && this.options.ecmaVersion >= 9) throw r3;
	this.raise(e, t);
}, $.readTmplToken = function() {
	for (var e = "", t = this.pos;;) {
		this.pos >= this.input.length && this.raise(this.start, "Unterminated template");
		var n = this.input.charCodeAt(this.pos);
		if (n === 96 || n === 36 && this.input.charCodeAt(this.pos + 1) === 123) return this.pos === this.start && (this.type === J.template || this.type === J.invalidTemplate) ? n === 36 ? (this.pos += 2, this.finishToken(J.dollarBraceL)) : (++this.pos, this.finishToken(J.backQuote)) : (e += this.input.slice(t, this.pos), this.finishToken(J.template, e));
		if (n === 92) e += this.input.slice(t, this.pos), e += this.readEscapedChar(!0), t = this.pos;
		else if (l1(n)) {
			switch (e += this.input.slice(t, this.pos), ++this.pos, n) {
				case 13: this.input.charCodeAt(this.pos) === 10 && ++this.pos;
				case 10:
					e += "\n";
					break;
				default: e += String.fromCharCode(n);
			}
			this.options.locations && (++this.curLine, this.lineStart = this.pos), t = this.pos;
		} else ++this.pos;
	}
}, $.readInvalidTemplateToken = function() {
	for (; this.pos < this.input.length; this.pos++) switch (this.input[this.pos]) {
		case "\\":
			++this.pos;
			break;
		case "$": if (this.input[this.pos + 1] !== "{") break;
		case "`": return this.finishToken(J.invalidTemplate, this.input.slice(this.start, this.pos));
		case "\r": this.input[this.pos + 1] === "\n" && ++this.pos;
		case "\n":
		case "\u2028":
		case "\u2029": ++this.curLine, this.lineStart = this.pos + 1;
	}
	this.raise(this.start, "Unterminated template");
}, $.readEscapedChar = function(e) {
	var t = this.input.charCodeAt(++this.pos);
	switch (++this.pos, t) {
		case 110: return "\n";
		case 114: return "\r";
		case 120: return String.fromCharCode(this.readHexChar(2));
		case 117: return i0(this.readCodePoint());
		case 116: return "	";
		case 98: return "\b";
		case 118: return "\v";
		case 102: return "\f";
		case 13: this.input.charCodeAt(this.pos) === 10 && ++this.pos;
		case 10: return this.options.locations && (this.lineStart = this.pos, ++this.curLine), "";
		case 56:
		case 57: if (this.strict && this.invalidStringToken(this.pos - 1, "Invalid escape sequence"), e) {
			var n = this.pos - 1;
			this.invalidStringToken(n, "Invalid escape sequence in template string");
		}
		default:
			if (t >= 48 && t <= 55) {
				var r = this.input.substr(this.pos - 1, 3).match(/^[0-7]+/)[0], i = parseInt(r, 8);
				return i > 255 && (r = r.slice(0, -1), i = parseInt(r, 8)), this.pos += r.length - 1, t = this.input.charCodeAt(this.pos), (r !== "0" || t === 56 || t === 57) && (this.strict || e) && this.invalidStringToken(this.pos - 1 - r.length, e ? "Octal literal in template string" : "Octal literal in strict mode"), String.fromCharCode(i);
			}
			return l1(t) ? (this.options.locations && (this.lineStart = this.pos, ++this.curLine), "") : String.fromCharCode(t);
	}
}, $.readHexChar = function(e) {
	var t = this.pos, n = this.readInt(16, e);
	return n === null && this.invalidStringToken(t, "Bad character escape sequence"), n;
}, $.readWord1 = function() {
	this.containsEsc = !1;
	for (var e = "", t = !0, n = this.pos, r = this.options.ecmaVersion >= 6; this.pos < this.input.length;) {
		var i = this.fullCharCodeAtPos();
		if (e1(i, r)) this.pos += i <= 65535 ? 1 : 2;
		else if (i === 92) {
			this.containsEsc = !0, e += this.input.slice(n, this.pos);
			var a = this.pos;
			this.input.charCodeAt(++this.pos) !== 117 && this.invalidStringToken(this.pos, "Expecting Unicode escape sequence \\uXXXX"), ++this.pos;
			var o = this.readCodePoint();
			(t ? __ : e1)(o, r) || this.invalidStringToken(a, "Invalid Unicode escape"), e += i0(o), n = this.pos;
		} else break;
		t = !1;
	}
	return e + this.input.slice(n, this.pos);
}, $.readWord = function() {
	var e = this.readWord1(), t = J.name;
	if (this.keywords.test(e)) {
		var n = o1(e);
		(!this.containsEsc || n !== J._in && n !== J._instanceof) && (t = n);
	}
	return this.finishToken(t, e);
}, pv.acorn = {
	Parser: pv,
	version: "8.19.2",
	defaultOptions: l0,
	Position: o0,
	SourceLocation: s0,
	getLineInfo: c0,
	Node: e2,
	TokenType: K,
	tokTypes: J,
	keywordTypes: i1,
	TokContext: uy,
	tokContexts: X,
	isIdentifierChar: e1,
	isIdentifierStart: __,
	Token: t3,
	isNewLine: l1,
	lineBreak: s1,
	lineBreakG: c1,
	nonASCIIwhitespace: d1
};
function i3(e, t) {
	return pv.parse(e, t);
}
// preview.js
async function a3(e, t) {
	let n = (await pg(e, {
		signal: t,
		cache: "no-store"
	})).body.getReader(), r = [], i = 0;
	for (;;) {
		let { value: e, done: t } = await n.read();
		if (t) break;
		if ((i += e.length) > 8388608) throw await n.cancel(), Error("Preview limited to 8 MiB. Download the original to open it.");
		r.push(e);
	}
	let a = new Uint8Array(await new Blob(r).arrayBuffer()), o = String.fromCharCode(...a.slice(0, 12)), s = o.startsWith("PNG\r\n\n") ? "image/png" : o.startsWith("ÿØÿ") ? "image/jpeg" : /^GIF8[79]a/.test(o) ? "image/gif" : /^RIFF....WEBP/s.test(o) ? "image/webp" : null;
	if (s) return { image: new Blob([a], { type: s }) };
	if (!o.startsWith("%PDF-") && !a.includes(0)) try {
		return { text: new TextDecoder("utf-8", {
			fatal: !0,
			ignoreBOM: !0
		}).decode(a) };
	} catch (e) {
		if (!(e instanceof TypeError)) throw e;
	}
	throw Error("No inline preview for this format. Download the original to open it.");
}
var o3 = 1e5;
function s3(e) {
	let t = e.split(".").at(-1).toLowerCase();
	if ([
		"js",
		"mjs",
		"json",
		"csv",
		"tsv"
	].includes(t)) return t;
	if ([
		"yaml",
		"yml",
		"toml",
		"ini",
		"env",
		"py",
		"sh",
		"bash",
		"rb"
	].includes(t)) return "hash";
	if ([
		"jsx",
		"ts",
		"tsx",
		"rs",
		"go",
		"java",
		"c",
		"h",
		"cpp",
		"cs",
		"jsonc"
	].includes(t)) return "slash";
	if ([
		"html",
		"xml",
		"svg",
		"css"
	].includes(t)) return "source";
}
function c3(e, t) {
	if (!(!e || e.length > o3)) try {
		if (t === "json" && JSON.parse(e), t === "js" || t === "mjs") try {
			i3(e, {
				ecmaVersion: "latest",
				sourceType: "module"
			});
		} catch (n) {
			if (t === "mjs") throw n;
			i3(e, {
				ecmaVersion: "latest",
				sourceType: "script"
			});
		}
	} catch (e) {
		if (e instanceof SyntaxError) {
			let n = e.loc ? " · Line " + e.loc.line + ", column " + (e.loc.column + 1) : "";
			return (t === "json" ? "Invalid JSON" : "JavaScript syntax") + n + " · " + e.message.replace(/ \(\d+:\d+\)$/, "");
		}
		return "Syntax check unavailable for this file.";
	}
}
function l3(e, t) {
	if (!["csv", "tsv"].includes(t) || e.length > o3 || e.includes("\"")) return;
	let n = e.replace(/\r?\n$/, "").split(/\r?\n/);
	if (n.length < 2 || n.length > 500) return;
	let r = n.map((e) => e.split(t === "csv" ? "," : "	")), i = r[0].length;
	if (i > 1 && i <= 32 && i * r.length <= 3e3 && r.every((e) => e.length === i)) return r;
}
function u3(e, t) {
	if (!t || [
		"source",
		"csv",
		"tsv"
	].includes(t) || e.length > o3) return [{ text: e }];
	let n = RegExp((t === "hash" ? /#[^\n]*/ : /\/\/[^\n]*/).source + "|\"(?:\\\\.|[^\"\\\\\\n])*\"|'(?:\\\\.|[^'\\\\\\n])*'|\\b(?:let|const|var|async|await|use|fn|def|class|pub|mut|if|else|for|in|while|return|import|from|export|function|true|false|null|None|True|False)\\b|\\b\\d+(?:\\.\\d+)?\\b|\\b\\w+(?=\\s*[:=])", "g"), r = [], i = 0;
	for (let t of e.matchAll(n)) {
		let n = t[0];
		if (r.length > 6e3) return [{ text: e }];
		t.index > i && r.push({ text: e.slice(i, t.index) }), i = t.index + n.length;
		let a = /^[#/]/.test(n) ? "comment" : /^\d/.test(n) ? "number" : /\s*[:=]/y.test(e.slice(i, i + 32)) ? "key" : /^['"]/.test(n) ? "string" : "keyword";
		r.push({
			text: n,
			kind: a
		});
	}
	return i < e.length && r.push({ text: e.slice(i) }), r;
}
function d3(e, t, n, r, i) {
	let a = u3(e, t);
	if (n < 0) return [
		a,
		[],
		[]
	];
	let o = [
		[],
		[],
		[]
	], s = 0;
	for (let t of a) {
		let i = s + t.text.length;
		for (let [a, c] of [
			n,
			n + r,
			i
		].entries()) {
			let n = Math.min(i, c);
			n > s && (o[a].push({
				text: e.slice(s, n),
				kind: t.kind
			}), s = n);
		}
	}
	if (i && i.length <= r) {
		let t = i.replace(/[.*+?^$(){}|[\]\\]/g, "\\$&"), a = [...e.slice(n, n + r).matchAll(new RegExp(t, "giu"))], s = 0;
		o[1] = o[1].flatMap(({ kind: e, text: t }) => {
			let n = [], r = s + t.length, o = s;
			for (let { index: c } of a) {
				let a = Math.min(r, c + i.length);
				a <= o || c >= r || (c > o && n.push({
					kind: e,
					text: t.slice(o - s, c - s)
				}), n.push({
					kind: e,
					matched: !0,
					text: t.slice(Math.max(c - s, 0), a - s)
				}), o = a);
			}
			return o < r && n.push({
				kind: e,
				text: t.slice(o - s)
			}), s = r, n;
		});
	}
	return o;
}
// Reader.svelte
var f3 = (e, t = d) => {
	var n = gf();
	im(no(n), 17, t, mp, (e, t) => {
		var n = m3(), r = M(n), i = (e) => {
			var n = p3(), r = N(n, !0);
			F(() => H(r, R(t).text)), V(e, n);
		}, a = (e) => {
			var n = hf();
			F(() => H(n, R(t).text)), V(e, n);
		};
		U(r, (e) => {
			R(t).matched ? e(i) : e(a, -1);
		}), T(n), F(() => um(n, 1, dp(R(t).kind))), V(e, n);
	}), V(e, n);
}, p3 = B("<mark> </mark>"), m3 = B("<span><!></span>"), h3 = B("<span class=\"location\"> </span>"), g3 = B("<div class=\"reader-pager\"><button class=\"icon\" aria-label=\"Previous result\"><!></button> <span aria-live=\"polite\"> </span> <button class=\"icon\" aria-label=\"Next result\"><!></button></div>"), _3 = B("<button>Original</button>"), e6 = B("<button class=\"copy\"> </button>"), t6 = B("<button class=\"copy\"><!> </button>"), n6 = B("<a class=\"download\"><!><span> </span></a>"), r6 = B("<p class=\"notice\" role=\"status\">ZIP download unavailable. Browse permitted files inside the folder.</p>"), i6 = B("<p class=\"notice\" role=\"status\">Stale · showing the last successful extraction.</p>"), a6 = B("<p class=\"notice\" role=\"status\"> </p>"), o6 = B("<p role=\"status\"> </p>"), s6 = B("<img/>"), c6 = B("<td> </td>"), l6 = B("<tr></tr>"), u6 = B("<table><tbody></tbody></table>"), d6 = B("<span class=\"passage\"><!></span><!>", 1), f6 = B("<pre><!><!></pre>"), p6 = B("<div class=\"document\"><!></div>"), m6 = B("<dialog aria-labelledby=\"file-title\"><div class=\"reader-head\"><div><span class=\"eyebrow\"> </span> <h2 id=\"file-title\"> </h2> <!></div> <!> <button class=\"icon\" aria-label=\"Close reader\"><!></button></div> <div class=\"reader-tools\"><div class=\"switch\" role=\"group\" aria-label=\"File view\"><button>Extracted</button> <!></div> <!> <!> <!></div> <!> <!> <!> <!></dialog>");
function h6(e, t) {
	rn(t, !0);
	let n = E(() => hg("/api/live/file", t.file)), r = E(() => /\.zip$/i.test(t.file.path)), i = E(() => R(r) || /\.zip\//i.test(t.file.path)), a = A(""), o = A(""), s = E(() => t.canDownload && (!R(i) || R(a) === R(n))), c = E(() => R(r) ? "Download ZIP" : "Download original"), l, u = A(void 0), d = A(!1), f = A(""), p = A(""), m = A(!1), h = A(""), g = A(""), _ = E(() => {
		if (R(d) || !t.file.preview || !Number.isSafeInteger(t.file.preview_start)) return -1;
		let e = new TextEncoder().encode(R(f));
		if (t.file.preview_start > e.length) return -1;
		let n = new TextDecoder("utf-8", { ignoreBOM: !0 }).decode(e.subarray(0, t.file.preview_start)).length;
		return R(f).startsWith(t.file.preview, n) ? n : -1;
	}), v = E(() => s3(t.file.path)), ee = E(() => c3(R(f), R(v))), te = E(() => d3(R(f), R(v), R(_), t.file.preview?.length, t.query)), y = E(() => R(d) && l3(R(f), R(v))), ne = A(!1);
	fh(() => {
		j(d, !!(t.file.live && t.canDownload && !R(r)), !0), l.showModal();
	}), ds(() => {
		if (j(a, j(o, ""), !0), !R(i) || !t.canDownload) return;
		let e = new AbortController(), r = R(n);
		return pg(r, {
			method: "HEAD",
			signal: e.signal,
			cache: "no-store"
		}).then(() => {
			e.signal.aborted || j(a, r, !0);
		}).catch(() => {
			e.signal.aborted || j(o, r, !0);
		}), () => e.abort();
	}), ds(() => {
		let e = new AbortController(), r = e.signal, i = R(d), a;
		return j(m, j(ne, !1), !0), j(f, j(p, j(g, ""), !0), !0), j(h, i ? "Loading live original…" : "Loading indexed text…", !0), (i ? a3(R(n), r) : mg(hg("/api/index/text", t.file), r)).then(async (e) => {
			r.aborted || (j(h, ""), e.image ? j(p, a = URL.createObjectURL(e.image), !0) : (j(f, e.text, !0), j(m, e.status === "stale"), R(f) || j(h, i ? "This file is empty." : e.status === "archive" ? "ZIP archive. Open its folder to browse indexed members." : e.status === "name only" ? "Name/path only" : e.status ? "Name/path only · " + e.status : "No extracted text is saved.", !0)), await cd(), r.aborted || R(u)?.scrollIntoView({ block: "center" }));
		}).catch((e) => {
			r.aborted || j(h, e.status === 404 ? i ? "The live original is missing. Check Extracted for saved text." : "No indexed text for this file. It may still be indexing or unsupported." : (i ? "Original: " : "Extracted: ") + e.message, !0);
		}), () => {
			e.abort(), a && URL.revokeObjectURL(a);
		};
	});
	async function re() {
		let e = R(f);
		try {
			await navigator.clipboard.writeText(e), R(f) === e && j(g, "Copied");
		} catch {
			j(g, "Select text to copy");
		}
	}
	var ie = m6(), ae = M(ie), oe = M(ae), se = M(oe), b = N(se), ce = P(se, 2), le = N(ce, !0), ue = P(ce, 2), de = (e) => {
		var n = h3(), r = N(n, !0);
		F((e) => H(r, e), [() => t.file.path.slice(0, t.file.path.lastIndexOf("/"))]), V(e, n);
	}, fe = E(() => t.file.path.includes("/"));
	U(ue, (e) => {
		R(fe) && e(de);
	}), T(oe);
	var pe = P(oe, 2), me = (e) => {
		var n = g3(), r = M(n);
		G(M(r), { name: "right" }), T(r);
		var i = P(r, 2), a = N(i, !0), o = P(i, 2);
		G(M(o), { name: "right" }), T(o), T(n), F(() => {
			r.disabled = !t.previous, H(a, t.position), o.disabled = !t.next;
		}), z("click", r, function(...e) {
			t.previous?.apply(this, e);
		}), z("click", o, function(...e) {
			t.next?.apply(this, e);
		}), V(e, n);
	};
	U(pe, (e) => {
		t.position && e(me);
	});
	var he = P(pe, 2);
	G(M(he), {
		name: "close",
		size: 22
	}), T(he), T(ae);
	var ge = P(ae, 2), _e = M(ge), x = M(_e), et = P(x, 2), tt = (e) => {
		var t = _3();
		F(() => W(t, "aria-pressed", R(d))), z("click", t, () => j(d, !0)), V(e, t);
	};
	U(et, (e) => {
		R(s) && !R(r) && e(tt);
	}), T(_e);
	var S = P(_e, 2), C = (e) => {
		var t = e6(), n = N(t, !0);
		F(() => H(n, R(ne) ? "Table" : "Source")), z("click", t, () => j(ne, !R(ne))), V(e, t);
	};
	U(S, (e) => {
		R(y) && e(C);
	});
	var w = P(S, 2), nt = (e) => {
		var t = t6(), n = M(t);
		G(n, {
			name: "copy",
			size: 16
		});
		var r = P(n, 1, !0);
		T(t), F(() => H(r, R(g) || "Copy")), z("click", t, re), V(e, t);
	};
	U(w, (e) => {
		R(f) && e(nt);
	});
	var rt = P(w, 2), it = (e) => {
		var r = n6(), i = M(r);
		G(i, {
			name: "download",
			size: 16
		});
		var a = N(P(i), !0);
		T(r), F((e) => {
			W(r, "aria-label", R(c)), W(r, "title", R(c)), W(r, "href", R(n)), W(r, "download", e), H(a, R(c));
		}, [() => t.file.path.split("/").at(-1)]), V(e, r);
	};
	U(rt, (e) => {
		R(s) && e(it);
	}), T(ge);
	var at = P(ge, 2), ot = (e) => {
		V(e, r6());
	};
	U(at, (e) => {
		R(r) && R(o) === R(n) && e(ot);
	});
	var st = P(at, 2), ct = (e) => {
		V(e, i6());
	};
	U(st, (e) => {
		R(m) && e(ct);
	});
	var lt = P(st, 2), ut = (e) => {
		var t = a6(), n = N(t, !0);
		F(() => H(n, R(ee))), V(e, t);
	};
	U(lt, (e) => {
		R(ee) && e(ut);
	}), lp(P(lt, 2), () => JSON.stringify([
		t.file.space,
		t.file.path,
		R(d)
	]), (e) => {
		var n = p6(), r = M(n), i = (e) => {
			var t = o6(), n = N(t, !0);
			F(() => H(n, R(h))), V(e, t);
		}, a = (e) => {
			var n = s6();
			F(() => {
				W(n, "src", R(p)), W(n, "alt", t.file.path);
			}), rf("error", n, () => j(h, "Image preview failed. Download the original to open it.")), tf(n), V(e, n);
		}, o = (e) => {
			var n = u6(), r = M(n);
			im(r, 21, () => R(y), mp, (e, t) => {
				var n = l6();
				im(n, 21, () => R(t), mp, (e, t) => {
					var n = c6(), r = N(n, !0);
					F(() => H(r, R(t))), V(e, n);
				}), T(n), V(e, n);
			}), T(r), T(n), F(() => W(n, "aria-label", t.file.path)), V(e, n);
		}, s = (e) => {
			var t = f6();
			let n;
			var r = M(t);
			f3(r, () => R(te)[0]);
			var i = P(r), a = (e) => {
				var t = d6(), n = no(t);
				f3(M(n), () => R(te)[1]), T(n), ch(n, (e) => j(u, e), () => R(u)), f3(P(n), () => R(te)[2]), V(e, t);
			};
			U(i, (e) => {
				R(_) >= 0 && e(a);
			}), T(t), F(() => n = um(t, 1, "", null, n, { source: !!R(v) })), V(e, t);
		};
		U(r, (e) => {
			R(h) ? e(i) : R(p) ? e(a, 1) : R(y) && !R(ne) ? e(o, 2) : e(s, -1);
		}), T(n), V(e, n);
	}), T(ie), ch(ie, (e) => l = e, () => l), F((e) => {
		H(b, `${t.file.space ?? ""} · ${R(d) ? "Live original" : "Indexed text"}`), H(le, e), W(x, "aria-pressed", !R(d));
	}, [() => t.file.path.split("/").at(-1)]), rf("close", ie, function(...e) {
		t.close?.apply(this, e);
	}), z("click", he, () => l.close()), z("click", x, () => j(d, !1)), V(e, ie), an();
}
af(["click"]);
// App.svelte
var g6 = B("<span class=\"badge\"> </span> <span role=\"status\"> </span> <button class=\"icon\" aria-label=\"Refresh overview\" title=\"Refresh overview\"><!></button>", 1), _6 = B("<kbd>Ctrl K</kbd>"), eb = B("<button class=\"icon\" type=\"button\" aria-label=\"Clear search\"><!></button>"), tb = B("<option> </option>"), nb = B("<button class=\"scrim\" tabindex=\"-1\" aria-label=\"Dismiss navigation\"></button>"), rb = B("<button class=\"icon\" aria-label=\"Close explorer\"><!></button>"), ib = B("<div><button class=\"expand\"><!></button> <button class=\"space\"><span> </span><small> </small></button></div> <!>", 1), ab = B("<a class=\"space\" href=\"/auth/login\">Sign in</a>"), ob = B("<button class=\"space\">Sign out</button>"), sb = B("<div class=\"mobile-state\"><!></div>"), cb = B("<span> </span>"), lb = B("<div class=\"activity\"><strong role=\"status\"> </strong> <span> </span> <!> <!></div>"), ub = B("<details class=\"availability\"><summary> </summary> <!> <!> <!></details>"), db = B("<p role=\"alert\" class=\"notice\"> <button>Retry</button></p>"), fb = B("<details class=\"notice\" open=\"\"><summary> </summary> </details>"), pb = B("<button class=\"back\">Back to results</button>"), mb = B("<div class=\"switch\" role=\"group\" aria-label=\"File source\"><button><!>Indexed files</button> <button><!>Folders</button></div>"), hb = B("<!> <button> </button>", 1), gb = B("<nav class=\"crumbs\" aria-label=\"Current directory\"><button>Root</button> <!></nav>"), _b = B("<a href=\"/web\">Reopen reader</a>"), e8 = B("<button>Try again</button>"), t8 = B("<div class=\"empty\" role=\"alert\"> <!></div>"), n8 = B("<div class=\"empty\"><!> <!></div>"), r8 = B("<button class=\"card\"><span class=\"space-name\"><span class=\"tile\"><!></span><strong> </strong></span> <span> </span> <span> <span class=\"mobile-unit\"> </span></span> <!></button>"), i8 = B("<div class=\"cards\"><div class=\"columns\"><span>Space</span><span>Browse</span><span>Indexed files</span></div> <!></div>"), a8 = B("<button class=\"archive-file\">ZIP file</button>"), o8 = B("<button class=\"directory\"><!><strong> </strong><!></button> <!>", 1), s8 = B("<button><!><strong> </strong><!></button>"), c8 = B("<span class=\"location\"> </span>"), l8 = B("<span class=\"preview\"><!></span>"), u8 = B("<button><!> <span class=\"detail\"><strong><!></strong> <!> <small><!></small> <!></span> <!></button>"), d8 = B("<li><!></li>"), f8 = B("<ul class=\"rows\"></ul>"), p8 = B("<div class=\"pages\"><button> </button></div>"), m8 = B("<nav class=\"pages\" aria-label=\"File pages\"><button>Previous</button> <button>Next</button></nav>"), h8 = B("<!> <!> <!>", 1), g8 = B("<header><button class=\"icon\" aria-label=\"Toggle sidebar\" aria-controls=\"library\"><!></button> <button class=\"brand\"><img width=\"30\" height=\"30\" alt=\"\"/><span> </span></button> <form role=\"search\"><fieldset><div class=\"query\"><!> <input type=\"search\" aria-keyshortcuts=\"Control+k Meta+k\" aria-label=\"Search indexed text and paths\"/> <!> <!></div> <select class=\"scope\" aria-label=\"Search scope\"><option>All Spaces</option><!></select> <select aria-label=\"Search method\" title=\"Search method\"><option>Full</option><option>Lexical</option><option> </option></select> <button class=\"primary\" aria-label=\"Search\"><!><span>Search</span></button></fieldset></form> <!></header> <div class=\"layout\"><!> <aside aria-label=\"Explorer\" id=\"library\"><nav aria-label=\"Space folders\"><div class=\"nav-title\"><p class=\"eyebrow\">Explorer</p> <!></div> <button class=\"space\"><!>Library</button> <p class=\"eyebrow\">Spaces</p> <!> <!></nav></aside> <main><!> <!> <!> <!> <!> <div class=\"section-head\"><div><h1 tabindex=\"-1\"> </h1></div> <div class=\"controls\"><!> <!></div></div> <!> <p role=\"status\" class=\"summary\"><!> <!></p> <!> <!></main></div> <!>", 1);
af([
	"click",
	"input",
	"change"
]);
// main.js
var _8 = JSON.parse(document.getElementById("settings").textContent);
document.title = "Search · " + _8.name, function(e, t) {
	return function(e, t) {
		return tp(e, t);
	}(e, t);
}(function(e, t) {
	rn(t, !0);
	let n = (e) => {
		var n = g6(), r = no(n), i = N(r, !0), a = P(r, 2);
		let o;
		var s = N(a, !0), c = P(a, 2);
		G(M(c), { name: "refresh" }), T(c), F(() => {
			H(i, t.snapshot ? "Snapshot" : "Live service"), o = um(a, 1, "health", null, o, { ok: R(he) === "Ready" }), H(s, R(he));
		}), z("click", c, ht), V(e, n);
	}, r = (e, t) => e.toLocaleString() + " " + t + (e === 1 ? "" : "s"), i = A(ua([])), a = A(""), o = E(() => R(i).find((e) => e.name === R(a))), s = E(() => t.originals.includes(R(a))), c = A(""), l = A(""), u = A(""), d = A(""), f = A(null), p, m = A(-1), h, g = window.matchMedia("(max-width: 760px)"), _ = A(ua(g.matches)), v = A(!g.matches), ee, te, y = new gh(), ne = new AbortController(), re = A(null), ie = A(null), ae = !0, oe = A(100);
	function se(e, n) {
		return t.originals.includes(e.name) ? R(re)(e, n) : R(ie)(e, n);
	}
	let b = A(!1), ce = E(() => R(b) && R(s)), le = A(""), ue = A(0), de = A([]), fe = A(null), pe = A(null), me = A(!1), he = A("Connecting"), ge = A(""), _e = A(null), x = A(!1), et = A(!1), tt = A(""), S = A(""), C = A(null), w = A(!1), nt, rt, at, ot, st, ct, lt, ut = !1;
	function dt(e) {
		return at?.abort(), at = new AbortController(), j(S, ""), e || (j(fe, null), j(de, []), j(et, !1), j(tt, "")), at.signal;
	}
	function ft() {
		at?.abort(), ct?.abort(), st?.abort(), clearTimeout(ot), j(me, j(x, j(et, !1), !0), !0), j(tt, ""), j(w, !0), h = p = j(f, null), j(m, -1), j(d, j(u, ""), !0), j(ue, 0), j(he, "Access changed"), j(S, "Your access changed. Reopen the reader to continue."), j(c, j(l, j(le, j(a, j(ge, ""), !0), !0), !0), !0), j(b, !1), j(i, j(de, []), !0), y.clear(), ne.abort(), j(re, j(ie, null)), j(v, !1), j(_e, j(pe, j(fe, j(C, null), !0), !0), !0), cd().then(() => rt?.focus());
	}
	async function pt() {
		if (R(w) || ct) return;
		ut = !1, ct = new AbortController();
		let e = ct.signal;
		try {
			let t = await mg("/api/spaces", e);
			if (e.aborted) return;
			if (j(i, t, !0), j(me, !0), (ae || !R(re)) && (j(re, _g("/api/live/directory", ne.signal)), ae = !1), j(ie, _g("/api/index/directory", ne.signal)), R(a) && !R(o)) ft();
			else if (R(x) || R(pe)) ut = !0;
			else {
				let e = R(o) ? Math.max(0, Math.floor((R(o).files - 1) / 30) * 30) : 0;
				gt(R(l) ? R(ue) : Math.min(R(ue), e), !1, R(et));
			}
		} catch (t) {
			e.aborted || (R(et) ? j(tt, t.message, !0) : j(S, t.message, !0), ut = !0);
		} finally {
			ct = null;
		}
	}
	async function mt() {
		if (j(pe, null), R(w)) return;
		let e = h;
		h = null, ut && await pt(), await cd(), R(w) || (e?.isConnected ? e : rt)?.focus({ preventScroll: !0 });
	}
	async function ht(e = !0) {
		if (R(w)) return;
		clearTimeout(ot), st?.abort(), st = new AbortController();
		let n = st.signal, r = R(C);
		try {
			let t = await mg("/health", n);
			if (n.aborted) return;
			if (j(C, t.progress, !0), j(_e, t, !0), j(ge, t.last_error || "", !0), j(he, t.degraded ? "Degraded" : R(C) ? "Indexing" : t.ready ? "Ready" : "Starting", !0), !t.ready) {
				j(me, !1), j(ge, R(ge) || "Opening the index…");
				return;
			}
			let i = t.instance_id + "/" + t.revision;
			(e || !R(C) && (r || i !== lt)) && (ae = !0), (e || !R(me) || lt !== i || r?.published !== R(C)?.published || r?.space !== R(C)?.space || !!r != !!R(C)) && (ut = !0), lt = i, ut && !R(pe) && !R(x) && pt();
		} catch (e) {
			if (!n.aborted) {
				if (t.signedIn) return ft();
				j(he, "Unavailable"), j(ge, e.message, !0), R(me) || j(S, e.message, !0);
			}
		} finally {
			!n.aborted && !R(w) && (ot = setTimeout(() => ht(!1), R(C) || !R(me) ? 400 : 2500));
		}
	}
	fh(() => {
		let e = () => {
			j(_, g.matches, !0), j(v, !R(_));
		}, n = (e) => {
			R(pe) || R(w) || (e.key === "Escape" && R(_) && R(v) && tn(), (e.ctrlKey || e.metaKey) && e.key === "k" && (e.preventDefault(), R(_) && j(v, !1), nt.focus(), nt.select()));
		};
		window.addEventListener("keydown", n);
		let r = (e) => {
			e.persisted && t.signedIn !== void 0 && location.reload();
		}, i = () => {
			t.signedIn && ft();
		}, a = () => {
			t.signedIn !== void 0 && ht(!1);
		};
		return g.addEventListener("change", e), window.addEventListener("accesschanged", ft), window.addEventListener("pagehide", i), window.addEventListener("pageshow", r), window.addEventListener("focus", a), ht(), () => {
			clearTimeout(ot), at?.abort(), st?.abort(), ct?.abort(), ne.abort(), window.removeEventListener("keydown", n), g.removeEventListener("change", e), window.removeEventListener("accesschanged", ft), window.removeEventListener("pagehide", i), window.removeEventListener("pageshow", r), window.removeEventListener("focus", a);
		};
	});
	async function gt(e = 0, t = !1, n = !1, r) {
		let s = document.activeElement, c = s?.closest(".rows"), d = dt(n);
		if (j(x, !0), t) {
			if (await cd(), d.aborted) return;
			rt.focus({ preventScroll: !0 }), window.scrollTo(0, 0);
		}
		try {
			let f;
			if (R(b)) {
				let e = "";
				f = await se(R(o), e);
				for (let t of R(le).split("/").filter(Boolean)) {
					if (d.aborted) return;
					let n = e ? e + "/" + t : t;
					if (!f.some((e) => e.is_dir && e.path === n)) break;
					e = n, f = await se(R(o), e);
				}
				d.aborted || j(le, e, !0);
			} else if (R(l)) {
				let i = await mg("/api/index/search", d, {
					query: R(l),
					options: {
						space: R(a) || null,
						mode: R(u) || void 0,
						offset: e,
						limit: 30
					}
				});
				if (d.aborted) return;
				if (j(fe, i.stats, !0), f = i.hits ?? i, !f.length && e && R(fe)) {
					let i = Math.max(0, Math.floor((R(fe).ranked_files - 1) / 30) * 30);
					if (i < e) return gt(i, t, n, r);
				}
			} else f = R(a) ? await gg(R(a), e, 30, d) : R(i);
			if (!d.aborted) {
				if (j(ue, e, !0), j(de, f), j(et, !0), j(tt, ""), await cd(), d.aborted) return;
				r !== void 0 && window.scrollTo(0, r), n && c && !s.isConnected && !R(pe) && rt.focus({ preventScroll: !0 });
			}
		} catch (e) {
			d.aborted || j(n ? tt : S, e.message, !0);
		} finally {
			d.aborted || j(x, !1);
		}
	}
	function _t() {
		p = {
			scope: R(a),
			folders: R(b),
			folder: R(le),
			folderLimit: R(oe),
			offset: R(ue),
			scroll: window.scrollY
		};
		let e = R(f);
		j(f, null), j(l, e.query, !0), j(c, e.draft, !0), j(a, j(d, e.scope, !0), !0), j(u, e.mode, !0), j(b, !1), gt(e.offset, !0, !1, e.scroll);
	}
	function en(e, t, n = "") {
		g.matches && j(v, !1), (R(l) || R(a) !== e || R(b) !== t || n !== R(le)) && (R(l) && (j(f, {
			query: R(l),
			draft: R(c),
			scope: R(a),
			mode: R(u),
			offset: R(ue),
			scroll: window.scrollY
		}, !0), p = null, j(l, j(c, ""), !0)), j(a, j(d, e, !0), !0), j(oe, 100), j(b, t, !0), j(le, n, !0), t && (y.add(JSON.stringify([e, ""])), n && y.add(JSON.stringify([e, n]))), gt(0, !0));
	}
	async function tn() {
		j(v, !R(v)), R(_) && (await cd(), R(v) ? te.querySelector("button").focus() : ee.focus());
	}
	function nn(e, t = "") {
		let n = JSON.stringify([e, t]);
		y.has(n) ? y.delete(n) : y.add(n);
	}
	function on() {
		R(x) && (at.abort(), j(x, !1), ut = !0);
	}
	function sn(e, n) {
		on(), j(m, -1), h = document.activeElement, j(pe, {
			...n,
			space: e,
			live: t.originals.includes(e)
		}, !0);
	}
	function cn(e, t) {
		on(), j(m, e, !0), h = t ?? document.querySelectorAll(".rows > li > button.hit")[e], j(pe, R(b) ? {
			...R(de)[e],
			space: R(a),
			live: R(ce)
		} : R(de)[e], !0);
	}
	function ln() {
		if (j(c, ""), R(l)) {
			j(l, "");
			let e = p;
			p = null, j(a, j(d, e.scope, !0), !0), j(b, e.folders, !0), j(le, e.folder, !0), j(oe, e.folderLimit, !0), gt(e.offset, !1, !1, e.scroll);
		}
		nt.focus();
	}
	var un = g8();
	rf("keydown", pa, function(e) {
		if (e.key !== "Tab" || !R(v) || !R(_) || R(pe)) return;
		let t = te.querySelectorAll("button, a"), n = t[0], r = t[t.length - 1];
		(e.shiftKey && e.target === n || !e.shiftKey && e.target === r) && (e.preventDefault(), (e.shiftKey ? r : n).focus());
	});
	var dn = no(un), fn = M(dn);
	G(M(fn), {
		name: "panel",
		size: 20
	}), T(fn), ch(fn, (e) => ee = e, () => ee);
	var pn = P(fn, 2), mn = M(pn), hn = N(P(mn), !0);
	T(pn);
	var gn = P(pn, 2), _n = M(gn), er = M(_n), tr = M(er);
	G(tr, {
		name: "search",
		size: 19
	});
	var D = P(tr, 2);
	nh(D), ch(D, (e) => nt = e, () => nt);
	var nr = P(D, 2), rr = (e) => {
		V(e, _6());
	};
	U(nr, (e) => {
		!R(c) && !R(_) && e(rr);
	});
	var ir = P(nr, 2), ar = (e) => {
		var t = eb();
		G(M(t), { name: "close" }), T(t), z("click", t, ln), V(e, t);
	};
	U(ir, (e) => {
		R(c) && e(ar);
	}), T(er);
	var or = P(er, 2), O = M(or);
	O.value = O.__value = "", im(P(O), 17, () => R(i), mp, (e, t) => {
		var n = tb(), r = N(n, !0), i = {};
		F(() => {
			H(r, R(t).name), i !== (i = R(t).name) && (n.value = (n.__value = i) ?? "");
		}), V(e, n);
	}), T(or);
	var sr;
	mm(or);
	var k = P(or, 2), cr = M(k);
	cr.value = cr.__value = "";
	var lr = P(cr);
	lr.value = lr.__value = "keyword";
	var ur = P(lr), dr = N(ur, !0);
	ur.value = ur.__value = "similarity", T(k);
	var fr;
	mm(k);
	var pr = P(k, 2);
	G(M(pr), { name: "search" }), it(), T(pr), T(_n), T(gn);
	var mr = P(gn, 2), hr = (e) => {
		n(e);
	};
	U(mr, (e) => {
		R(_) || e(hr);
	}), T(dn);
	var gr = P(dn, 2), _r = M(gr), ei = (e) => {
		var t = nb();
		z("click", t, tn), V(e, t);
	};
	U(_r, (e) => {
		R(_) && R(v) && e(ei);
	});
	var ti = P(_r, 2), ni = M(ti), ri = M(ni), ii = P(M(ri), 2), ai = (e) => {
		var t = rb();
		G(M(t), { name: "close" }), T(t), z("click", t, tn), V(e, t);
	};
	U(ii, (e) => {
		R(_) && e(ai);
	}), T(ri);
	var oi = P(ri, 2);
	G(M(oi), { name: "stack" }), it(), T(oi);
	var si = P(oi, 4);
	im(si, 17, () => R(i), (e) => e.name, (e, t, n, r) => {
		let i = E(() => y.has(JSON.stringify([R(t).name, ""]))), o = E(() => R(a) === R(t).name);
		var s = ib(), c = no(s);
		let u;
		var d = M(c);
		G(M(d), {
			name: "right",
			size: 16
		}), T(d);
		var f = P(d, 2), p = M(f), m = N(p, !0), h = N(P(p), !0);
		T(f), T(c);
		var g = P(c, 2), _ = (e) => {
			{
				let n = E(() => R(o) && R(b) ? R(le) : null);
				lg(e, {
					get space() {
						return R(t);
					},
					path: "",
					directory: se,
					get expanded() {
						return y;
					},
					toggle: nn,
					get current() {
						return R(n);
					},
					visit: en,
					open: sn
				});
			}
		};
		U(g, (e) => {
			R(i) && e(_);
		}), F((e) => {
			u = um(c, 1, "space-row", null, u, { chosen: R(o) && !R(l) && R(b) && !R(le) }), W(d, "aria-label", "Toggle folders for " + R(t).name), W(d, "aria-expanded", R(i)), W(f, "title", R(t).name), W(f, "aria-current", R(o) && !R(l) && R(b) && !R(le) ? "page" : void 0), H(m, R(t).name), H(h, e);
		}, [() => R(t).files.toLocaleString()]), z("click", d, () => nn(R(t).name)), z("click", f, () => en(R(t).name, !0)), V(e, s);
	});
	var ci = P(si, 2), li = (e) => {
		V(e, ab());
	}, ui = (e) => {
		var n = ob();
		z("click", n, async () => {
			let e = await fetch("/auth/logout", {
				method: "POST",
				redirect: "manual",
				headers: { "X-Reader-Context": t.readerContext }
			});
			e.type === "opaqueredirect" ? location.replace("/web") : [401, 409].includes(e.status) ? ft() : j(ge, "Sign out failed. Try again.");
		}), V(e, n);
	};
	U(ci, (e) => {
		!R(w) && t.signedIn === !1 ? e(li) : !R(w) && t.signedIn && e(ui, 1);
	}), T(ni), T(ti), ch(ti, (e) => te = e, () => te);
	var di = P(ti, 2), fi = M(di), pi = (e) => {
		var t = sb(), r = M(t);
		n(r), T(t), V(e, t);
	};
	U(fi, (e) => {
		R(_) && e(pi);
	});
	var mi = P(fi, 2), hi = (e) => {
		var t = lb(), n = M(t), i = N(n), a = P(n, 2), o = N(a, !0), s = P(a, 2), c = (e) => {
			var t = cb(), n = N(t);
			F((e) => H(n, `${e ?? ""} embedded`), [() => r(R(C).embedded, "chunk")]), V(e, t);
		};
		U(s, (e) => {
			R(C).embedded && e(c);
		});
		var l = P(s, 2), u = (e) => {
			var t = cb(), n = N(t);
			F(() => H(n, `${R(C).published ?? ""} newly published`)), V(e, t);
		};
		U(l, (e) => {
			R(C).published && e(u);
		}), T(t), F(() => {
			H(i, `${R(C).phase === "preparing" ? "Preparing index" : R(C).phase === "publishing" ? "Saving index" : R(C).phase === "discovering" ? "Discovering files" : "Indexing"}${R(C).space ? " · " + R(C).space : ""}`), H(o, R(C).phase === "preparing" ? R(C).processed + " files prepared" : R(C).visited + " visited · " + R(C).processed + " checked");
		}), V(e, t);
	};
	U(mi, (e) => {
		R(C) && e(hi);
	});
	var gi = P(mi, 2), _i = (e) => {
		var t = ub(), n = M(t), r = N(n, !0), i = P(n, 2), a = (e) => {
			var t = hf();
			F((e) => H(t, `Search by name or path. ${e ?? ""}.`), [() => Object.entries(R(_e).skip_reasons).map(([e, t]) => t + " " + e).join(" · ")]), V(e, t);
		};
		U(i, (e) => {
			R(_e).skipped && e(a);
		});
		var o = P(i, 2), s = (e) => {
			V(e, hf("Stale files show the last successful extraction."));
		};
		U(o, (e) => {
			R(_e).stale && e(s);
		});
		var c = P(o, 2), l = (e) => {
			V(e, hf("Extraction failed. Check the service log."));
		};
		U(c, (e) => {
			R(_e).failed && e(l);
		}), T(t), F((e) => H(r, e), [() => [
			R(_e).skipped && R(_e).skipped + " name only",
			R(_e).stale && R(_e).stale + " stale",
			R(_e).failed && R(_e).failed + " failed"
		].filter(Boolean).join(" · ")]), V(e, t);
	};
	U(gi, (e) => {
		(R(_e)?.skipped || R(_e)?.stale || R(_e)?.failed) && e(_i);
	});
	var ea = P(gi, 2), ta = (e) => {
		var t = db(), n = M(t), r = P(n);
		T(t), F(() => H(n, `Showing the previous view. ${R(tt) ?? ""} `)), z("click", r, ht), V(e, t);
	};
	U(ea, (e) => {
		R(tt) && e(ta);
	});
	var na = P(ea, 2), ra = (e) => {
		var t = fb(), n = M(t), r = N(n), i = P(n, 1, !0);
		T(t), F(() => {
			H(r, `${R(he) ?? ""} · Service details`), H(i, R(ge));
		}), V(e, t);
	};
	U(na, (e) => {
		R(ge) && e(ra);
	});
	var ia = P(na, 2), aa = M(ia), oa = M(aa), sa = N(oa, !0);
	ch(oa, (e) => rt = e, () => rt), T(aa);
	var ca = P(aa, 2), la = M(ca), da = (e) => {
		var t = pb();
		z("click", t, _t), V(e, t);
	};
	U(la, (e) => {
		R(f) && e(da);
	});
	var fa = P(la, 2), ma = (e) => {
		var t = mb(), n = M(t);
		G(M(n), { name: "stack" }), it(), T(n);
		var r = P(n, 2);
		G(M(r), { name: "folder" }), it(), T(r), T(t), F(() => {
			W(n, "aria-pressed", !R(b)), W(r, "aria-pressed", R(b));
		}), z("click", n, () => R(b) && en(R(a), !1)), z("click", r, () => !R(b) && en(R(a), !0)), V(e, t);
	};
	U(fa, (e) => {
		R(o) && !R(l) && e(ma);
	}), T(ca), T(ia);
	var ha = P(ia, 2), ga = (e) => {
		var t = gb(), n = M(t), r = P(n, 2), i = (e) => {
			var t = gf();
			im(no(t), 17, () => R(le).split("/"), mp, (e, t, n) => {
				var r = hb(), i = no(r);
				G(i, {
					name: "right",
					size: 14
				});
				var o = P(i, 2), s = N(o, !0);
				F(() => H(s, R(t))), z("click", o, () => en(R(a), !0, R(le).split("/").slice(0, n + 1).join("/"))), V(e, r);
			}), V(e, t);
		};
		U(r, (e) => {
			R(le) && e(i);
		}), T(t), z("click", n, () => en(R(a), !0)), V(e, t);
	};
	U(ha, (e) => {
		R(b) && R(le) && e(ga);
	});
	var _a = P(ha, 2), eo = M(_a), to = (e) => {
		var t = hf();
		F(() => H(t, R(S) ? "" : "Loading…")), V(e, t);
	}, ro = (e) => {
		var t = hf();
		t.nodeValue = "", V(e, t);
	}, io = (e) => {
		var t = hf();
		F((e) => H(t, `${R(de).length ? R(ue) + 1 + "–" + (R(ue) + R(de).length) + " of " : ""}${e ?? ""}${R(fe)?.mode === "hybrid" ? " · Hybrid candidates" : ""}`), [() => r(R(fe)?.ranked_files ?? R(de).length, "ranked file")]), V(e, t);
	}, ao = (e) => {
		var t = hf();
		F((e) => H(t, `${R(ce) ? "Live originals" : "Indexed paths"} · ${e ?? ""}`), [() => r(R(de).length, "item")]), V(e, t);
	}, oo = (e) => {
		var t = hf();
		F((e, n) => H(t, `${e ?? ""} · ${n ?? ""}`), [() => r(R(o).files, "indexed file"), () => r(R(o).chunks, "chunk")]), V(e, t);
	}, so = (e) => {
		var t = hf();
		F((e, n) => H(t, `${e ?? ""} · ${n ?? ""}`), [() => r(R(i).length, "Space"), () => r(R(i).reduce((e, t) => e + t.files, 0), "indexed file")]), V(e, t);
	};
	U(eo, (e) => {
		!R(me) || R(x) && !R(et) ? e(to) : R(S) ? e(ro, 1) : R(l) ? e(io, 2) : R(b) ? e(ao, 3) : R(o) ? e(oo, 4) : e(so, -1);
	});
	var co = P(eo, 2), lo = (e) => {
		V(e, hf("· Updating…"));
	};
	U(co, (e) => {
		R(et) && R(x) && e(lo);
	}), T(_a);
	var uo = P(_a, 2), fo = (e) => {
		i_(e, {
			get stats() {
				return R(fe);
			},
			get mode() {
				return R(u);
			}
		});
	};
	U(uo, (e) => {
		R(fe) && e(fo);
	});
	var po = P(uo, 2), mo = (e) => {
		var t = t8(), n = M(t, !0), r = P(n), i = (e) => {
			V(e, _b());
		}, a = (e) => {
			var t = e8();
			z("click", t, ht), V(e, t);
		};
		U(r, (e) => {
			R(w) ? e(i) : e(a, -1);
		}), T(t), F(() => H(n, R(S))), V(e, t);
	}, ho = (e) => {
		var n = h8(), i = no(n), s = (e) => {
			var t = n8(), n = M(t);
			{
				let e = E(() => R(l) ? "search" : "folder");
				G(n, {
					get name() {
						return R(e);
					},
					size: 28
				});
			}
			var r = P(n, 2), i = (e) => {
				V(e, hf("Indexing is in progress. No saved results yet."));
			}, o = (e) => {
				V(e, hf("No saved results. Check service details above."));
			}, s = (e) => {
				V(e, hf("No matches. Try another term or Space."));
			}, c = (e) => {
				V(e, hf("This directory is empty."));
			}, u = (e) => {
				V(e, hf("No indexed files on this page."));
			}, d = (e) => {
				V(e, hf("No Spaces configured."));
			};
			U(r, (e) => {
				R(C) && !R(ce) ? e(i) : R(ge) && !R(ce) ? e(o, 1) : R(l) ? e(s, 2) : R(b) ? e(c, 3) : R(a) ? e(u, 4) : e(d, -1);
			}), T(t), V(e, t);
		}, c = (e) => {
			var n = i8();
			im(P(M(n), 2), 17, () => R(de), mp, (e, n) => {
				var r = r8(), i = M(r), a = M(i);
				G(M(a), {
					name: "stack",
					size: 18
				}), T(a);
				var o = N(P(a), !0);
				T(i);
				var s = P(i, 2);
				let c;
				var l = N(s, !0), u = P(s, 2), d = M(u, !0), f = N(P(d), !0);
				T(u), G(P(u, 2), { name: "right" }), T(r), F((e, t, r) => {
					H(o, R(n).name), c = um(s, 1, "source-label", null, c, { available: e }), H(l, t), H(d, r), H(f, R(n).files === 1 ? " indexed file" : " indexed files");
				}, [
					() => t.originals.includes(R(n).name),
					() => t.originals.includes(R(n).name) ? "Live folders" : "Indexed folders",
					() => R(n).files.toLocaleString()
				]), z("click", r, () => {
					en(R(n).name, !0);
				}), V(e, r);
			}), T(n), V(e, n);
		}, u = (e) => {
			var t = f8();
			im(t, 23, () => R(b) ? R(de).slice(0, R(oe)) : R(de), (e) => JSON.stringify([
				e.space ?? R(a),
				e.path,
				e.is_dir
			]), (e, t, n) => {
				var i = d8();
				let o;
				var s = M(i), c = (e) => {
					let r = E(() => R(t).path.split("/").at(-1));
					var i = gf(), o = no(i), s = (e) => {
						var n = o8(), i = no(n), o = M(i);
						G(o, {
							name: "folder",
							size: 21
						});
						var s = P(o), c = N(s, !0);
						G(P(s), { name: "right" }), T(i);
						var l = P(i, 2), u = (e) => {
							var n = a8();
							F(() => W(n, "aria-label", "Open archive file " + R(r))), z("click", n, () => sn(R(a), R(t))), V(e, n);
						};
						U(l, (e) => {
							R(t).archive && e(u);
						}), F(() => H(c, R(r))), z("click", i, () => en(R(a), !0, R(t).path)), V(e, n);
					}, c = (e) => {
						var t = s8(), i = M(t);
						G(i, {
							name: "file",
							size: 21
						});
						var a = P(i), o = N(a, !0);
						G(P(a), { name: "right" }), T(t), F(() => H(o, R(r))), z("click", t, (e) => cn(R(n), e.currentTarget)), V(e, t);
					};
					U(o, (e) => {
						R(t).is_dir ? e(s) : e(c, -1);
					}), V(e, i);
				}, u = (e) => {
					var i = u8();
					let a;
					var o = M(i);
					G(o, {
						name: "file",
						size: 21
					});
					var s = P(o, 2), c = M(s), u = M(c);
					{
						let e = E(() => R(t).path.split("/").at(-1));
						o_(u, {
							get text() {
								return R(e);
							},
							get query() {
								return R(l);
							}
						});
					}
					T(c);
					var d = P(c, 2), f = (e) => {
						var n = c8(), r = N(n, !0);
						F((e) => H(r, e), [() => R(t).path.slice(0, R(t).path.lastIndexOf("/"))]), V(e, n);
					}, p = E(() => R(t).path.includes("/"));
					U(d, (e) => {
						R(p) && e(f);
					});
					var m = P(d, 2), h = M(m), g = (e) => {
						var n = hf();
						F(() => H(n, `${R(t).space ?? ""} · ${R(t).status === "archive" ? "ZIP archive" : R(t).status === "stale" ? "Stale · last saved text" : R(t).status === "name only" ? "Name/path only" : "Name/path only · " + R(t).status}`)), V(e, n);
					}, _ = (e) => {
						var n = hf();
						F((e) => H(n, e), [() => R(l) ? R(t).space + " · Chunk " + (R(t).ordinal + 1) + " · Score " + R(t).score.toFixed(3) : r(R(t).bytes, "byte") + " · " + r(R(t).chunks, "chunk")]), V(e, n);
					};
					U(h, (e) => {
						R(t).status ? e(g) : e(_, -1);
					}), T(m);
					var v = P(m, 2), ee = (e) => {
						var n = l8();
						o_(M(n), {
							get text() {
								return R(t).preview;
							},
							get query() {
								return R(l);
							}
						}), T(n), V(e, n);
					};
					U(v, (e) => {
						R(t).preview && e(ee);
					}), T(s), G(P(s, 2), { name: "right" }), T(i), F(() => a = um(i, 1, "", null, a, { hit: !!R(l) })), z("click", i, (e) => cn(R(n), e.currentTarget)), V(e, i);
				};
				U(s, (e) => {
					R(b) ? e(c) : e(u, -1);
				}), T(i), F(() => o = um(i, 1, "", null, o, { archive: R(b) && R(t).archive })), V(e, i);
			}), T(t), V(e, t);
		};
		U(i, (e) => {
			R(de).length ? !R(a) && !R(l) ? e(c, 1) : e(u, -1) : e(s);
		});
		var d = P(i, 2), f = (e) => {
			var t = p8(), n = M(t), r = N(n);
			T(t), F(() => H(r, `Show more (${R(de).length - R(oe)})`)), z("click", n, () => j(oe, R(oe) + 100)), V(e, t);
		};
		U(d, (e) => {
			R(b) && R(oe) < R(de).length && e(f);
		});
		var p = P(d, 2), m = (e) => {
			var t = m8(), n = M(t), r = P(n), i = P(r);
			T(t), F(() => {
				n.disabled = !R(ue), H(r, ` Page ${R(ue) / 30 + 1} `), i.disabled = R(l) ? !R(fe)?.has_more : R(de).length < 30 || R(ue) + R(de).length >= R(o).files;
			}), z("click", n, () => gt(R(ue) - 30, !0)), z("click", i, () => gt(R(ue) + 30, !0)), V(e, t);
		};
		U(p, (e) => {
			!R(b) && (R(l) ? R(ue) || R(fe)?.has_more : R(o) && (R(ue) || R(de).length < R(o).files)) && e(m);
		}), V(e, n);
	};
	U(po, (e) => {
		R(S) ? e(mo) : R(me) && R(et) && e(ho, 1);
	}), T(di), T(gr);
	var go = P(gr, 2), _o = (e) => {
		{
			let n = E(() => R(l) && R(m) >= 0 ? R(ue) + R(m) + 1 : 0), r = E(() => R(l) && R(m) > 0 ? () => cn(R(m) - 1) : null), i = E(() => R(l) && R(m) >= 0 && R(m) + 1 < R(de).length ? () => cn(R(m) + 1) : null), a = E(() => t.originals.includes(R(pe).space));
			h6(e, {
				get file() {
					return R(pe);
				},
				get position() {
					return R(n);
				},
				get previous() {
					return R(r);
				},
				get next() {
					return R(i);
				},
				get query() {
					return R(l);
				},
				get canDownload() {
					return R(a);
				},
				close: mt
			});
		}
	};
	U(go, (e) => {
		R(pe) && e(_o);
	}), F(() => {
		dn.inert = R(_) && R(v), W(fn, "aria-expanded", R(v)), W(pn, "aria-label", t.name + " home"), W(mn, "src", ug), H(hn, t.name), _n.disabled = !R(me), rh(D, R(c)), W(D, "placeholder", R(_) ? "Search" : "Search indexed text and paths"), sr !== (sr = R(d)) && (or.value = (or.__value = sr) ?? "", pm(or, sr)), ur.disabled = !t.embeddings, H(dr, t.embeddings ? "Semantic" : "Semantic · no model"), fr !== (fr = R(u)) && (k.value = (k.__value = fr) ?? "", pm(k, fr)), W(ti, "hidden", !R(v)), W(oi, "aria-current", !R(a) && !R(l) ? "page" : void 0), di.inert = R(v) && R(_), H(sa, R(l) ? "Results for “" + R(l) + "”" : R(a) || "Library");
	}), z("click", fn, tn), z("click", pn, () => en("", !1)), rf("submit", gn, function(e) {
		e.preventDefault();
		let t = R(c).trim();
		if (!t) return ln();
		R(l) || (p = {
			scope: R(a),
			folders: R(b),
			folder: R(le),
			folderLimit: R(oe),
			offset: R(ue),
			scroll: window.scrollY
		}), j(l, t, !0), j(a, R(d), !0), j(b, !1), j(f, null), gt(0, !0);
	}), z("input", D, (e) => {
		j(c, e.target.value, !0), !R(c) && R(l) && ln();
	}), z("change", or, (e) => function(e) {
		j(d, e, !0), R(l) && (j(a, e, !0), gt(0, !0));
	}(e.target.value)), z("change", k, (e) => {
		j(u, e.target.value, !0), R(l) && gt(0, !0);
	}), z("click", oi, () => en("", !1)), V(e, un), an();
}, {
	target: document.body,
	props: _8
});
