# H1 Intraday Setup — Method Ghaith v1

**Source:** User teaching session 2026-06-17 (Telegram). Wildan menjelaskan step-by-step.
**Status:** DEFINITIF. Ga ubah tanpa ACC eksplisit.

---

## 7-Step Intraday Entry

### Step 1: Mark Opening Zone
- H1 01:00 candle (commodity/forex) atau 07:00 (crypto)
- Zone = LOW sampai HIGH
- Aktif sampai hari itu beres (intraday only)

### Step 2: Tunggu Close Outside Zone = Breaksolid
- Close > zone_high = bullish breaksolid
- Close < zone_low = bearish breaksolid

### Step 3: Close Tipis? (validasi)
- **Visual:** candle yang body-nya **bukan impulsive bgt** (ga full body menutupi zone)
- Kalo close tipis → **HARUS break MINOR juga** (BS line paling bawah, yellow mark paling bawah di chart)
- Ini konfluensi buat validasi break yg lemah

### Step 4: Close Strong → Major Aja Cukup
- Kalo close impulsive (full body menutupi zone dengan kuat)
- Major break (topmost yellow) cukup valid
- Minor ga wajib break

### Step 5: Tunggu Pullback
- Setelah break valid, harga biasanya pullback dulu
- Tarik fibo of breaksolid move (origin → break extreme)

### Step 6: Cari BS Line di 0.618 - 1
- **Cari line breaksolid (BS) di level 0.618 sampai 1**
- Ada BS line di range ini? → **Sniper LIMIT ORDER di 1st touch** (BS line yang masih fresh = belum ke-hit)
- Ini entry-nya, BUKAN generic "fresh area"

### Step 7: Ga Ada BS Line di 0.618-1? → Entry di 0.618
- Default fallback kalo ga ada BS line di 0.618-1 range

---

## KEY DEFINITIONS (PENTING - JANGAN ULANGI ERROR)

| Istilah | Definisi |
|---|---|
| **ENTRY** | **LIMIT ORDER di LINE BREAKSOLID** (bukan "fresh area" generik) |
| **Limit order BELUM KE-HIT** | Fresh (siap di-sniper, line belum pernah ke-touch) |
| **Limit order KE-HIT** | **1st tap** (line sudah pernah ke-touch 1x, status: fresh → old) |
| **1st tap** | Wick nyentuh line BS 1x (line sebelumnya fresh). JANGAN entry, expect reversal/consume |
| **Major BS** | Topmost (HTF level) |
| **Minor BS** | Paling bawah (smaller structure, yellow mark paling bawah) |
| **Close tipis** | Candle body ga impulsive (visual, NO numeric threshold) |
| **Yellow marks** | Major + minor BS lines yang lo identify manual di chart H1 |

---

## Screening Checklist (pas screen case)

1. **Identify** major + minor BS line (yellow marks) di chart H1
2. **Validasi** close vs opening zone
   - Close tipis? → juga break minor
   - Close strong? → major break cukup
3. **Tunggu pullback** + tarik fibo of breaksolid
4. **Cari BS line** di 0.618-1
   - Ada → sniper LIMIT ORDER di 1st touch (BS line yg masih fresh)
   - Ga ada → entry di 0.618 (default)

---

## 🎯 ENTRY FILTER (BUKAN METHOD — 1 baris decision rule)

**HANYA entry kalo line BS fresh (belum pernah ke-touch). Line yg sudah 1st tap (udah pernah ke-touch 1x) → JANGAN entry, expect reversal.**

```
Line BS = fresh (belum pernah ke-touch)?
  ↓ ya → Limit order sniper di line itu
  ↓ tidak (sudah pernah ke-touch 1x) → SKIP
```

## 📚 Glossary: 1st Tap Lifecycle

```
Phase 0: Line BS baru di-create dari breaksolid candle
   status: FRESH (belum pernah ke-touch, siap di-sniper)
   ↓
   wick nyentuh line itu 1x
   ↓
Phase 1: 1st tap (line consumed)
   status: OLD (sudah pernah ke-touch, JANGAN entry)
   ↓
   wick nyentuh 2x → line dihapus (delete by tap count)
```

**Counter, bukan signal.** Line fresh = SIGNAL ENTRY. Line old = NO ENTRY.

---

## Breaksolid Filter Rules (4 klarifikasi, integrated step 2-4)

1. **Break + break previous candle** = momentum filter, weak break = reversal = LOSS
2. **1 tap = strong reject = line "consumed"** (deleted)
3. **No buffer** (close harus strict beyond, no tolerance)
4. **Wick pierce + close back** = fake break = liquidity = INVALID (delete) = reversal

---

## Loss Cause Hierarchy

| Cause | Avoidable? |
|---|---|
| Breaksolid zone invalid (close tipis tapi minor ga break) | ✅ AVOIDABLE |
| Wrong direction read (sell limit di lembah, M5-202 mistake) | ✅ AVOIDABLE |
| Liquidity sweep missed (fake break taken as real) | ✅ AVOIDABLE |
| **Major invisible** (invisible major liquidity at HTF) | ❌ **FUNDAMENTAL LIMIT, accept** |

---

## Mirror Image (Bearish)

- Mark Opening Zone (sama)
- Tunggu close < zone_low
- Close tipis? → break minor (highest yellow mark) juga
- Pullback ke fibo 0.618-1 → cari BS line → sniper SELL LIMIT di 1st touch
- Ga ada? → entry di 0.618

Struktur sama persis, cuma mirror.

---

## Context

- **Focus:** H1 intraday ONLY. Kalo intraday oke, TF lain auto masuk (gaperlu ribet).
- **Win/loss ratio target:** Besar (8:1 - 250:1). "Win 5000, lose 622" atau "lose 22, win 5600".
- **Risk:** SL = fixed 100p (LOCKED, per method)
- **TP:** fibo 0.55 (TP1) + final TP (per method v1.2.4)

---

## Common Errors to Avoid (Bahlil's corrections)

- ❌ Panggil fibo 0.618 sebagai "fresh area" (WRONG — fresh area = breaksolid level)
- ❌ Define liquidity via narrative keyword (WRONG — wick-pierce-no-close, mechanical)
- ❌ Propose compound D1+sig+ltf (WRONG — simple 2-filter, just BS line + zone validation)
- ❌ Auto-promote DRAFT to permanent (WRONG — Bahlil ACC dulu)
- ❌ Edit engine or learned-rules.json (WRONG — Hermes RESEARCH-ONLY)

---

## Related Files

- **Ghaith indicator** (Pine Script v6, 1304 lines): `/home/admin/Hermes-Ghaits/references/ghaith-indicator.pine`
- **Method authority**: `/home/admin/Hermes-Ghaits/method/decision-rules.md` (v1.2.4)
- **Decision rules (skill)**: `~/.hermes/skills/productivity/ghaith-agent/SKILL.md`
