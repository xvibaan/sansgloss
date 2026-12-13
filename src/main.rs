//! sansgloss: a small Rust scanner for generic AI-design defaults.
//!
//! Written from scratch by ViBAAN. The idea and the tell
//! catalogue were inspired by the MIT-licensed `avoid-ai-design` skill
//! by ungspirit (https://github.com/funboy322/avoid-ai-design); no code
//! or text was copied from it. See LICENSE and SKILL.md.
//!
//! A finding means "a default nobody chose", never proof that a model
//! made the page. Judge the stack (distinct tells per file), not one hit.

use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Sev { P0, P1, P2 }
impl Sev {
    fn label(self) -> &'static str { match self { Sev::P0 => "P0", Sev::P1 => "P1", Sev::P2 => "P2" } }
}

struct Rule {
    id: &'static str,
    sev: Sev,
    name: &'static str,
    why: &'static str,
    fix: &'static str,
    patterns: &'static [&'static str],
    min_hits: usize,
}

#[derive(Clone, Debug)]
struct Finding {
    file: String,
    line: usize,
    id: &'static str,
    sev: Sev,
    name: &'static str,
    why: &'static str,
    fix: &'static str,
    hits: usize,
    note: String,
}

// ---------- colour helpers (original implementation) ----------
#[derive(Clone, Copy, Debug)]
struct Rgb { r: f64, g: f64, b: f64 }

fn parse_hex(s: &str) -> Option<Rgb> {
    let h = s.trim().trim_start_matches('#');
    let expand = |c: u8| -> Option<f64> { u8::from_str_radix(&format!("{0}{0}", c as char), 16).ok().map(|v| v as f64) };
    match h.len() {
        3 | 4 => Some(Rgb { r: expand(h.as_bytes()[0])?, g: expand(h.as_bytes()[1])?, b: expand(h.as_bytes()[2])? }),
        6 | 8 => Some(Rgb {
            r: u8::from_str_radix(&h[0..2], 16).ok()? as f64,
            g: u8::from_str_radix(&h[2..4], 16).ok()? as f64,
            b: u8::from_str_radix(&h[4..6], 16).ok()? as f64,
        }),
        _ => None,
    }
}

/// returns (hue 0..360, saturation %, lightness %)
fn hsl(c: Rgb) -> (f64, f64, f64) {
    let (r, g, b) = (c.r / 255.0, c.g / 255.0, c.b / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    let d = max - min;
    if d == 0.0 { return (0.0, 0.0, l * 100.0); }
    let s = d / (1.0 - (2.0 * l - 1.0).abs());
    let h = if max == r { ((g - b) / d) % 6.0 } else if max == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    ((h * 60.0 + 360.0) % 360.0, s * 100.0, l * 100.0)
}

fn luminance(c: Rgb) -> f64 {
    let f = |v: f64| { let v = v / 255.0; if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
    0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
}

fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    let (hi, lo) = if x > y { (x, y) } else { (y, x) };
    (hi + 0.05) / (lo + 0.05)
}

fn hue_in(h: f64, lo: f64, hi: f64) -> bool {
    if lo <= hi { h >= lo && h <= hi } else { h >= lo || h <= hi }
}

fn colours_in(text: &str) -> Vec<Rgb> {
    let re = Regex::new(r"#[0-9a-fA-F]{3,8}\b").unwrap();
    re.find_iter(text).filter_map(|m| parse_hex(m.as_str())).collect()
}

// ---------- the rule table ----------
// Patterns are deliberately simple and explainable. min_hits keeps a
// single deliberate use from being flagged where repetition is the tell.
const RULES: &[Rule] = &[
    Rule { id: "SD4", sev: Sev::P1, name: "All-caps tracked labels everywhere", why: "Template chrome that appears whatever the subject is.", fix: "Keep a label only when it adds information; set it in sentence case.", patterns: &[r"uppercase[^\x22']{0,60}tracking-(wide|wider|widest)", r"text-transform:\s*uppercase"], min_hits: 3 },
    Rule { id: "SD4m", sev: Sev::P2, name: "Monospace used as decoration", why: "Mono on tiny labels and controls is flavour, not information design.", fix: "Mono only for code and numbers a reader scans.", patterns: &[r"font-mono[^\x22']{0,60}text-(xs|\[1[0-2]px\])", r"(?i)(button|input|select|textarea)[^{]{0,40}\{[^}]*font-family:[^;}]*mono"], min_hits: 2 },
    Rule { id: "SD4d", sev: Sev::P2, name: "Middle-dot meta strings", why: "'A \u{b7} B \u{b7} C' is stock chrome, not a content decision.", fix: "Write the metadata as a plain sentence or a real list.", patterns: &[r"[^\s<>{}\u{b7}][^<>{}\n\u{b7}]{0,40}\s\u{b7}\s[^<>{}\n]{1,60}"], min_hits: 2 },
    Rule { id: "SD4w", sev: Sev::P2, name: "'WORD \u{2014} fragment' labels", why: "Uppercase word, spaced dash, fragment: a generated label shape.", fix: "Use a plain label that says the thing.", patterns: &[r"\b[A-Z][A-Z0-9]{2,}(\s[A-Z0-9]{2,})*\s[\u{2014}\u{2013}]\s[A-Za-z]"], min_hits: 1 },
    Rule { id: "SD5", sev: Sev::P1, name: "One accented word in the headline", why: "Painting one word is emphasis without a type hierarchy (italic serif form is T3).", fix: "Let size, weight and the line break carry the headline.", patterns: &[r"(?is)<h[12]\b[^>]*>[^<]{2,80}<(span|em|i|mark)\b[^>]*>[^<]{1,40}</(span|em|i|mark)>"], min_hits: 1 },
    Rule { id: "SD6", sev: Sev::P1, name: "Decorative 01 / 02 / 03 markers", why: "Numbers mean order; on an unordered list they imitate rigour.", fix: "Number only real sequences.", patterns: &[r">\s*[/\[(#]?\s*0[1-9]\s*[\])]?\s*<"], min_hits: 3 },
    Rule { id: "SD7", sev: Sev::P2, name: "Fake window chrome", why: "Traffic-light dots are the stock product shot when there is no product shot.", fix: "Show a real screen or a real state of the product.", patterns: &[r"(?i)#(ff5f57|febc2e|ffbd2e|28c840|27c93f)\b", r"(?i)class(Name)?=[\x22'][^\x22']*\b(titlebar|traffic|window-chrome)\b"], min_hits: 1 },
    Rule { id: "SD8", sev: Sev::P2, name: "Emerald as the purple-avoiding accent", why: "With purple ruled out, emerald is the next reflex accent.", fix: "Tie the accent to the brand and give it a job.", patterns: &[r"(?i)#(10b981|059669|34d399|6ee7b7|047857)\b", r"\b(bg|text|from|to|border|ring)-emerald-\d{3}\b"], min_hits: 1 },
    Rule { id: "T1", sev: Sev::P0, name: "Inter as the only face", why: "Inter is the default of nearly every AI tool and component library.", fix: "Choose faces for this product and pair them by role.", patterns: &[r"(?i)font-family:\s*[\x22']?Inter\b", r"family=Inter\b", r"\bInter\s*\(\s*\{"], min_hits: 1 },
    Rule { id: "T2", sev: Sev::P1, name: "Tasteful-free-font cluster", why: "Space Grotesk, Geist, Syne, Sora, Instrument Serif, Fraunces, Cal Sans: the non-generic choices that became generic.", fix: "Keep the face only if the subject earns it, and pair it.", patterns: &[r"(?i)(font-family:[^;}{]*|family=)(space[ +]grotesk|geist|syne|sora|instrument[ +]serif|fraunces|cal[ +]sans)"], min_hits: 1 },
    Rule { id: "T4", sev: Sev::P1, name: "Geist left untouched", why: "Geist is the Next.js starter face; unpaired it says the starter shipped.", fix: "Replace or pair it deliberately.", patterns: &[r"from\s+[\x22']geist/font", r"\bGeistSans\b", r"\bGeist\s*\(\s*\{"], min_hits: 1 },
    Rule { id: "C1", sev: Sev::P0, name: "Purple / indigo gradient", why: "The canonical unchosen gradient.", fix: "One dominant colour and one accent with a job, from the subject.", patterns: &[r"(?i)(linear|radial|conic)-gradient\([^;{}]*(indigo|violet|purple|fuchsia|#6366f1|#8b5cf6|#a855f7)", r"\bbg-(gradient|linear)[^\x22']*\b(from|via|to)-(indigo|violet|purple|fuchsia)-\d"], min_hits: 1 },
    Rule { id: "C2", sev: Sev::P1, name: "Indigo / violet primary buttons", why: "The accent defaulted instead of being chosen.", fix: "Tie the primary action to the brand colour.", patterns: &[r"\bbg-(indigo|violet|purple)-[4-7]00\b"], min_hits: 1 },
    Rule { id: "C5", sev: Sev::P2, name: "Coloured glow shadows", why: "A saturated shadow is decoration, not elevation.", fix: "Shadow for elevation only, neutral in colour.", patterns: &[r"\bshadow-(indigo|violet|purple|pink|fuchsia|blue|sky|cyan|emerald|teal)-\d{3}", r"(?i)box-shadow:[^;}{]*(rgba?\((99|139|168|59|14),\s*(102|92|85|130|165))"], min_hits: 1 },
    Rule { id: "C6", sev: Sev::P0, name: "Gradient-filled headline text", why: "A dated flourish that also weakens legibility.", fix: "Solid ink; emphasis from size and weight.", patterns: &[r"bg-clip-text[^\x22']*text-transparent", r"text-transparent[^\x22']*bg-clip-text", r"background-clip:\s*text"], min_hits: 1 },
    Rule { id: "C11", sev: Sev::P1, name: "Decorative orbs and glow blobs", why: "Blurred circles behind the hero are atmosphere with no subject.", fix: "Cut them; depth from the product itself.", patterns: &[r"rounded-full[^\x22']*blur-(2xl|3xl)", r"(^|\s)(orb|blob|bokeh|glow-blob)s?(\s|$|-)", r"filter:\s*blur\(\s*([3-9]\d|\d{3,})px\)"], min_hits: 1 },
    Rule { id: "L1", sev: Sev::P0, name: "Pill badge over a centred hero", why: "Badge, centred headline, centred subhead, two buttons: no spatial decision.", fix: "Open with the most characteristic real thing; break symmetry on purpose.", patterns: &[r"(?is)(pill|badge|rounded-full)[\s\S]{0,900}<h1\b"], min_hits: 1 },
    Rule { id: "L2", sev: Sev::P0, name: "Three identical icon cards", why: "Equal cards with an icon chip each is the most copied SaaS pattern.", fix: "Vary size and density, or write features as prose.", patterns: &[r"\b(md:|lg:)?grid-cols-3\b", r"repeat\(\s*3\s*,\s*1fr\s*\)"], min_hits: 1 },
    Rule { id: "L4", sev: Sev::P1, name: "Round-number stat strip", why: "Placeholder proof; one true specific number beats four invented ones.", fix: "Real numbers with a source, or cut the strip.", patterns: &[r">\s*\d[\d.,]*\s*(\+|%|\u{2605}|[KMB]\+?)\s*<"], min_hits: 3 },
    Rule { id: "L6", sev: Sev::P1, name: "One centred shell for every section", why: "One width forever is a reflex, not a layout.", fix: "Vary width by section role.", patterns: &[r"\bcontainer\b[^\x22']*\bmx-auto\b", r"\bmax-w-7xl\b[^\x22']*\bmx-auto\b"], min_hits: 3 },
    Rule { id: "L7", sev: Sev::P1, name: "Three pricing tiers, Most Popular ring", why: "The stock pricing template regardless of the real offer.", fix: "Let the structure follow the actual plans.", patterns: &[r"(?i)most popular"], min_hits: 1 },
    Rule { id: "L8", sev: Sev::P1, name: "Four-column footer with newsletter box", why: "The universal generated footer, whether the links exist or not.", fix: "Build the footer from what the site actually has.", patterns: &[r"(?is)<footer\b[\s\S]{0,4000}?(newsletter|subscribe)"], min_hits: 1 },
    Rule { id: "L10", sev: Sev::P2, name: "Faint grid or dot backdrop", why: "The stock technical backdrop that says engineering without showing any.", fix: "Plain ground, or the product's real grid with real units.", patterns: &[r"(linear|radial)-gradient\([^;{}]*1px\s*,\s*transparent", r"\bbg-(grid|dot)\b"], min_hits: 1 },
    Rule { id: "L11", sev: Sev::P1, name: "Big number as the hero", why: "A huge numeral with no source is the fastest way to look data-driven.", fix: "Lead with the product; keep the number only when it is the product.", patterns: &[r"text-(6xl|7xl|8xl|9xl)[^>]{0,80}>\s*[\d.,]+\s*(%|x|\+)"], min_hits: 1 },
    Rule { id: "L12", sev: Sev::P2, name: "Tilted product mockup", why: "The tilt makes the product harder to read to look dynamic.", fix: "Show the screen flat and readable.", patterns: &[r"perspective\([^)]*\)\s*rotateX", r"\[transform:perspective"], min_hits: 1 },
    Rule { id: "K1", sev: Sev::P0, name: "Untouched shadcn base theme", why: "The starter deployed without theming.", fix: "Theme base colour, radius and primitives before shipping.", patterns: &[r"\x22baseColor\x22\s*:\s*\x22(zinc|slate|neutral|stone|gray)\x22", r"--primary:\s*222\.2\s+47\.4%"], min_hits: 1 },
    Rule { id: "K8", sev: Sev::P1, name: "Default --radius left as-is", why: "The default radius is a fingerprint of an untouched theme.", fix: "Set radius by element role, from the direction.", patterns: &[r"--radius:\s*0\.(5|625)rem"], min_hits: 1 },
    Rule { id: "K2", sev: Sev::P1, name: "Same big radius and soft shadow everywhere", why: "Identical radius, padding and shadow flatten hierarchy into a template.", fix: "Radius and elevation express hierarchy; some surfaces stay flat.", patterns: &[r"rounded-(2xl|3xl)[^\x22']*shadow-(lg|xl)", r"shadow-(lg|xl)[^\x22']*rounded-(2xl|3xl)"], min_hits: 3 },
    Rule { id: "K3", sev: Sev::P1, name: "Glassmorphism by reflex", why: "Frosted translucent surfaces on everything, without layering.", fix: "Blur only where layering is real, like a nav over scroll.", patterns: &[r"backdrop-blur", r"backdrop-filter:\s*blur"], min_hits: 2 },
    Rule { id: "K4", sev: Sev::P1, name: "Coloured side-stripe cards", why: "A coloured left or top border stripe is a stock emphasis move.", fix: "Emphasis from weight, scale, background or position.", patterns: &[r"border-l-[24][^\x22']*border-(indigo|violet|purple|blue|cyan|emerald|green|amber|rose|pink)-", r"border-(l|t)-\[3px\]"], min_hits: 1 },
    Rule { id: "K5", sev: Sev::P2, name: "Sparkle pill above the title", why: "A capsule that announces nothing.", fix: "Remove it unless it carries real dated news.", patterns: &[r"(?i)(\u{2728}|\u{2726})[^<]{0,60}(new|beta|v\d)", r"(?i)rounded-full[^>]{0,120}sparkle"], min_hits: 1 },
    Rule { id: "K6", sev: Sev::P1, name: "Icon in a tinted rounded square", why: "The stock feature-icon treatment, used unedited.", fix: "Drop the chip, or make icon treatment a real decision.", patterns: &[r"rounded-(xl|2xl)[^\x22']*bg-(indigo|violet|purple|blue|cyan|emerald|green|amber|rose|pink|primary)[^\x22']*/1[05]"], min_hits: 2 },
    Rule { id: "K9", sev: Sev::P1, name: "Default dark SaaS card", why: "Near-black surface, white-10 hairline, faint shadow: the unmodified dark card.", fix: "A real dark palette; separate surfaces by more than a hairline.", patterns: &[r"bg-(zinc|gray|neutral|slate)-9(00|50)[^\x22']*border-white/10"], min_hits: 1 },
    Rule { id: "K10", sev: Sev::P1, name: "Stock effect-library components", why: "The same spotlight, beams and shimmer on every launch.", fix: "Build one effect tied to the product, or cut it.", patterns: &[r"\b(Spotlight|BackgroundBeams|AnimatedBeam|ShimmerButton|BorderBeam|Meteors|SparklesCore|AuroraBackground|DotPattern|GridPattern|RetroGrid|OrbitingCircles|TextGenerateEffect|TypewriterEffect|HeroHighlight|WavyBackground|InfiniteMovingCards|BentoGrid|MagicCard|NeonGradientCard|ShineBorder|AnimatedGradientText|RainbowButton|FlipWords|HoverBorderGradient|MovingBorder|GlowingEffect)\b"], min_hits: 1 },
    Rule { id: "K13", sev: Sev::P2, name: "Pulsing status dot", why: "Signals activity the page may not have.", fix: "Live state only where state is actually live.", patterns: &[r"animate-ping"], min_hits: 1 },
    Rule { id: "K14", sev: Sev::P2, name: "Checks in tinted circles", why: "The list-item twin of the icon chip.", fix: "A plain list, or a comparison table where a mark means something.", patterns: &[r"rounded-full[^\x22']*bg-(green|emerald|primary)[^\x22']*/1[05][^>]{0,200}(Check|check|\u{2713})"], min_hits: 1 },
    Rule { id: "M1", sev: Sev::P2, name: "Same fade-up on every section", why: "Reflexive entrance, not choreography.", fix: "One or two high-impact moments; vary intent.", patterns: &[r"data-aos=[\x22']fade-up", r"initial=\{\{\s*opacity:\s*0,\s*y:\s*\d+", r"fadeInUp|fade-up"], min_hits: 3 },
    Rule { id: "M4", sev: Sev::P2, name: "Bounce and elastic easing", why: "Overshooting springs read dated and generic in interfaces.", fix: "Ease out without overshoot.", patterns: &[r"animate-bounce", r"easeOutBack|ease-out-back", r"cubic-bezier\([^)]*1\.[2-9]"], min_hits: 1 },
    Rule { id: "M5", sev: Sev::P2, name: "Count-up stat animation", why: "Theatre around hollow numbers.", fix: "Show the number; make it true.", patterns: &[r"\b(NumberTicker|CountUp|count-up)\b"], min_hits: 1 },
    Rule { id: "M7", sev: Sev::P2, name: "Headline that types itself", why: "Makes the visitor wait for a sentence they could read at once.", fix: "Set the headline.", patterns: &[r"\b(TypewriterEffect|react-type-animation|typed\.js)\b", r"@keyframes\s+typing"], min_hits: 1 },
    Rule { id: "M8", sev: Sev::P2, name: "Every card lifts on hover", why: "Hover motion promises an action; on a static card it lies.", fix: "Animate hover only on things a person can activate.", patterns: &[r"hover:-translate-y-\d", r"\.card:hover\s*\{[^}]*translateY\(-"], min_hits: 3 },
    Rule { id: "M9", sev: Sev::P2, name: "Auto-scrolling logo strip", why: "Moving logos cannot be read and look busier than a still row.", fix: "A still row of real customers, or one named case study.", patterns: &[r"animate-marquee", r"react-fast-marquee", r"\bMarquee\b"], min_hits: 1 },
    Rule { id: "I2", sev: Sev::P1, name: "Emoji as interface icons", why: "A lazy substitute for real iconography.", fix: "A real icon set chosen for the direction, or no icons.", patterns: &[r"[\u{1F300}-\u{1FAFF}\u{2600}-\u{27BF}]"], min_hits: 4 },
    Rule { id: "I3", sev: Sev::P1, name: "Worn icon set, sparkle for AI", why: "Sparkles, Zap, Rocket, Shield in the same roles, unedited.", fix: "Icons for meaning; retire the sparkle for AI.", patterns: &[r"\b(Sparkles|Sparkle)\b", r"from\s+[\x22']lucide-react[\x22']"], min_hits: 1 },
    Rule { id: "CP1", sev: Sev::P1, name: "Vague aspirational headline", why: "Brand-agnostic filler that could front any product.", fix: "Say what it does, for whom, in concrete terms.", patterns: &[r"(?i)\b(elevate your|build the future|all-in-one (platform|solution|workspace)|scale without limits|unleash the power|revolutioni[sz]e (your|the way)|transform (your|the way)|supercharge your|next-generation)\b"], min_hits: 1 },
    Rule { id: "CP2", sev: Sev::P2, name: "Beige superlatives", why: "The microcopy equivalent of beige.", fix: "A concrete claim, a number, or a verb.", patterns: &[r"(?i)\b(seamless(ly)?|cutting-edge|best-in-class|world-class|effortless(ly)?|game-?changing|next-level|state-of-the-art|blazing(ly)?[- ]fast)\b"], min_hits: 2 },
    Rule { id: "CP3", sev: Sev::P1, name: "Arrow glyph welded to a label", why: "A real button does not need an arrow character glued on.", fix: "Drop the glyph; a real icon only where it adds meaning.", patterns: &[r"[\u{2192}\u{2190}\u{2191}\u{2193}]\s*[\x22'<]"], min_hits: 2 },
    Rule { id: "CP4", sev: Sev::P2, name: "Tricolon slogan", why: "Three one-word adjectives in a row, by reflex.", fix: "One concrete claim instead of three.", patterns: &[r"(?i)\b(faster|smarter|simpler|bigger|better|easier|stronger),\s+(faster|smarter|simpler|bigger|better|easier|stronger),\s+(faster|smarter|simpler|bigger|better|easier|stronger)\b"], min_hits: 1 },
    Rule { id: "CP6", sev: Sev::P2, name: "Generic call-to-action label", why: "A button should say exactly what happens.", fix: "Name the action and its object; keep the verb through the flow.", patterns: &[r"(?i)>\s*(get started|learn more|click here|submit)\s*<"], min_hits: 2 },
    Rule { id: "CP7", sev: Sev::P2, name: "'Not X. Y.' slogan", why: "The denial-then-reveal cadence is a copy tell.", fix: "Say the positive claim plainly.", patterns: &[r"(?i)\bnot (another|just) [^.]{2,40}\.\s", r"(?i)\bstop \w+ing\.\s+start \w+ing\b", r"(?i)it'?s not a \w+, it'?s a"], min_hits: 1 },
    Rule { id: "CP8", sev: Sev::P2, name: "Unsourced social-proof claim", why: "Proof nobody can check.", fix: "Name customers with permission, link a case study, or cut it.", patterns: &[r"(?i)\b(trusted by|join|loved by)\s+[\d,]+\+?\s+(teams|developers|founders|companies|users)\b"], min_hits: 1 },
    Rule { id: "CP9", sev: Sev::P2, name: "First-name-and-initial testimonials", why: "Quotes signed 'Sarah K.' cannot be checked.", fix: "Full name and company with permission, or cut the quote.", patterns: &[r"\b[A-Z][a-z]+\s[A-Z]\.,\s*(Product Manager|Founder|CEO|CTO|Designer|Developer|Manager)\b"], min_hits: 2 },
    Rule { id: "IM4", sev: Sev::P1, name: "Placeholder avatars or media", why: "Generated stand-ins where real content belongs.", fix: "Real avatars and a real product screenshot.", patterns: &[r"(?i)(dicebear|boring-avatars|pravatar\.cc|i\.pravatar)"], min_hits: 1 },
    Rule { id: "IM5", sev: Sev::P1, name: "Five-star row on every testimonial", why: "Nobody rated anything; it imitates a review.", fix: "A rating only from a real, linked source.", patterns: &[r"\u{2605}{5}", r"Array\(5\)[^;]{0,80}Star"], min_hits: 1 },
    Rule { id: "IM6", sev: Sev::P1, name: "Template placeholder content left in", why: "Demo data from the starter, still shipped.", fix: "The product's own names and realistic sample data.", patterns: &[r"(?i)\b(acme inc|john doe|jane doe|lorem ipsum|m@example\.com)\b"], min_hits: 1 },
    Rule { id: "F1", sev: Sev::P1, name: "Generator signature left in", why: "It names the tool that shipped the page.", fix: "Remove build-time taggers and generator meta.", patterns: &[r"(?i)(lovable-tagger|gpt-engineer|v0\.dev|bolt\.new|lovable\.dev)"], min_hits: 1 },
    Rule { id: "F3", sev: Sev::P1, name: "Framework starter left in", why: "The scaffold shipped as the product.", fix: "Real metadata, real favicon, delete starter assets.", patterns: &[r"(?i)(create next app|vite \+ react|get started by editing|next\.svg|vercel\.svg|vite\.svg)"], min_hits: 1 },
    Rule { id: "F2", sev: Sev::P2, name: "Section-label comments", why: "Comments that only name the section below them.", fix: "Delete comments that repeat the markup; keep decisions.", patterns: &[r"\{/\*\s*(Hero|Features|Pricing|Footer|Header|Testimonials|FAQ|CTA)[^*]{0,30}\*/\}", r"<!--\s*(Hero|Features|Pricing|Footer|Header)\s*(Section)?\s*-->"], min_hits: 3 },
    Rule { id: "A1", sev: Sev::P2, name: "Templated onboarding", why: "The same three-slide tour whatever the first task is.", fix: "Start on the first real task; teach in place.", patterns: &[r"(?i)(skip|next)[\s\S]{0,400}(progress dots|onboarding)"], min_hits: 1 },
    Rule { id: "A2", sev: Sev::P2, name: "Stock empty state", why: "Fills space without saying what will appear or why.", fix: "Show what the screen holds with data and the one action that fills it.", patterns: &[r"(?i)\b(no (projects|items|data|results|orders|products) yet|nothing here yet|get started by creating your first)\b"], min_hits: 1 },
    Rule { id: "A3", sev: Sev::P1, name: "Vague error copy", why: "Polite, but the person cannot act on it.", fix: "What failed, why if known, and what to do next.", patterns: &[r"(?i)\b(something went wrong|an error occurred|please try again later|oops!)\b"], min_hits: 1 },
    Rule { id: "A4", sev: Sev::P1, name: "Overstuffed dashboard", why: "Every module a dashboard could have, none chosen for this job.", fix: "First screen answers the one question the person opens it for.", patterns: &[r"(?i)(ai insights|tip of the day|getting[- ]started checklist|what'?s new|quick actions|upgrade to pro)"], min_hits: 3 },
    Rule { id: "A5", sev: Sev::P1, name: "Stock KPI card row", why: "Four cards with a big number and a percent from last month.", fix: "The few numbers that drive a decision, with context.", patterns: &[r"(?i)[+-]\d+(\.\d+)?%\s+from last month"], min_hits: 2 },
];

// ---------- scanning ----------
const EXTS: &[&str] = &["html", "htm", "css", "scss", "sass", "less", "js", "jsx", "ts", "tsx", "mjs", "cjs", "vue", "svelte", "astro", "mdx", "json"];
const SKIP_DIRS: &[&str] = &["node_modules", ".git", "dist", "build", "out", ".next", ".nuxt", ".svelte-kit", ".output", "coverage", "vendor", ".turbo", ".vercel", ".cache", "target"];
const EXAMPLE_DIRS: &[&str] = &["examples", "example", "fixtures", "__fixtures__", "__mocks__", "stories", ".storybook"];

fn collect(path: &Path, include_examples: bool, out: &mut Vec<PathBuf>) {
    if path.is_file() { out.push(path.to_path_buf()); return; }
    let Ok(entries) = std::fs::read_dir(path) else { return };
    let mut items: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    items.sort();
    for item in items {
        let name = item.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        if item.is_dir() {
            if item.symlink_metadata().map(|m| m.file_type().is_symlink()).unwrap_or(false) { continue; }
            if SKIP_DIRS.contains(&name.as_str()) { continue; }
            if !include_examples && EXAMPLE_DIRS.contains(&name.as_str()) { continue; }
            collect(&item, include_examples, out);
        } else if item.extension().map(|e| EXTS.contains(&e.to_string_lossy().to_lowercase().as_str())).unwrap_or(false) {
            out.push(item);
        }
    }
}

fn line_of(text: &str, byte_idx: usize) -> usize {
    text[..byte_idx.min(text.len())].matches('\n').count() + 1
}

/// Lines a person marked as a deliberate choice: `sansgloss-ignore: SD1`
/// on or just above the line, or `sansgloss-ignore-file: SD1, SD4`.
fn ignored_ids(text: &str) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    let re = Regex::new(r"sansgloss-ignore-file:\s*([A-Za-z0-9, ]*)").unwrap();
    for cap in re.captures_iter(text) {
        let ids = cap[1].trim();
        if ids.is_empty() { set.insert("*".to_string()); }
        for id in ids.split(',') { let id = id.trim(); if !id.is_empty() { set.insert(id.to_uppercase()); } }
    }
    set
}

fn line_ignored(lines: &[&str], line: usize, id: &str) -> bool {
    for idx in [line.wrapping_sub(2), line.wrapping_sub(1)] {
        if let Some(l) = lines.get(idx) {
            if let Some(rest) = l.split("sansgloss-ignore:").nth(1) {
                if rest.split(|c: char| !c.is_ascii_alphanumeric()).any(|t| t.eq_ignore_ascii_case(id)) { return true; }
            }
        }
    }
    false
}

fn special_checks(file: &str, text: &str, out: &mut Vec<Finding>) {
    let colours = colours_in(text);
    let has = |pred: &dyn Fn(Rgb) -> bool| colours.iter().any(|c| pred(*c));
    let cream = |c: Rgb| { let (h, s, l) = hsl(c); l >= 89.0 && l < 99.5 && s >= 12.0 && hue_in(h, 20.0, 60.0) };
    let terracotta = |c: Rgb| { let (h, s, l) = hsl(c); hue_in(h, 355.0, 28.0) && s >= 45.0 && (35.0..=68.0).contains(&l) };
    let near_black = |c: Rgb| hsl(c).2 <= 9.0;
    let acid = |c: Rgb| { let (h, s, l) = hsl(c); (hue_in(h, 70.0, 160.0) && s >= 55.0 && (38.0..=72.0).contains(&l)) || (hue_in(h, 355.0, 18.0) && s >= 60.0 && (40.0..=65.0).contains(&l)) };
    let slate = |c: Rgb| { let (h, s, l) = hsl(c); hue_in(h, 195.0, 245.0) && s >= 15.0 && l <= 24.0 };
    let espresso = |c: Rgb| { let (h, s, l) = hsl(c); hue_in(h, 10.0, 45.0) && s >= 12.0 && l <= 22.0 };
    let orange = |c: Rgb| { let (h, s, l) = hsl(c); hue_in(h, 12.0, 42.0) && s >= 60.0 && (40.0..=65.0).contains(&l) };
    let sand = |c: Rgb| { let (h, s, l) = hsl(c); hue_in(h, 20.0, 60.0) && s >= 12.0 && l >= 72.0 && l < 99.5 };
    let lower = text.to_lowercase();

    let mut push = |id, sev, name, why, fix, note: String| {
        out.push(Finding { file: file.to_string(), line: 1, id, sev, name, why, fix, hits: 1, note });
    };

    if has(&cream) && has(&terracotta) {
        push("SD1", Sev::P1, "Cream ground with terracotta accent", "The warm-cream cluster models reach for to look tasteful.", "Take ground and accent from the subject, not from 'warm and editorial'.", "cream + terracotta colours present".into());
    }
    if (has(&near_black) || lower.contains("bg-zinc-950") || lower.contains("bg-neutral-950")) && (has(&acid) || Regex::new(r"\b(text|bg|border)-(lime|green|emerald|cyan)-(300|400|500)\b").unwrap().is_match(text)) {
        push("SD2", Sev::P1, "Near-black ground with one bright signal", "The dark twin of the cream cluster: technical and confident by default.", "Go dark only when the product earns it; theme a palette, not one neon on black.", "near-black + bright signal colour".into());
    }
    // SD9 is about the page ground, not any colour that appears anywhere.
    let ground: Vec<Rgb> = {
        let mut g = Vec::new();
        for pat in [r"(?i)(?:background(?:-color)?|--(?:ground|background|bg))\s*:\s*([^;}{]+)", r"bg-\[(#[0-9a-fA-F]{3,8})\]"] {
            if let Ok(re) = Regex::new(pat) {
                for cap in re.captures_iter(text) { g.extend(colours_in(&cap[1])); }
            }
        }
        g
    };
    let ground_is = |pred: &dyn Fn(Rgb) -> bool| ground.iter().any(|c| pred(*c));
    if ground_is(&slate) || (ground_is(&espresso) && has(&orange)) || (ground_is(&sand) && !(has(&cream) && has(&terracotta))) {
        push("SD9", Sev::P1, "Vendor-named default palette", "Slate navy, espresso with orange, and beige sand are named fallbacks.", "Take the ground from the subject's own world.", "slate / espresso / sand palette present".into());
    }
    // C10 one-note palette: five or more tinted colours inside 30 degrees
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut hues: Vec<f64> = Vec::new();
    for c in &colours {
        let (h, s, l) = hsl(*c);
        if s >= 12.0 && (6.0..=97.0).contains(&l) {
            let key = format!("{:.0}-{:.0}-{:.0}", c.r, c.g, c.b);
            if seen.insert(key) { hues.push(h); }
        }
    }
    if hues.len() >= 5 {
        hues.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mut gap = 360.0 - hues[hues.len() - 1] + hues[0];
        for w in hues.windows(2) { gap = gap.max(w[1] - w[0]); }
        let spread = 360.0 - gap;
        if spread <= 30.0 {
            push("C10", Sev::P1, "One-note palette", "Ground, ink and accents from one hue family; no second colour for a second job.", "Keep neutrals neutral; give each colour a different job.", format!("{} tinted colours within {:.0} degrees of hue", hues.len(), spread));
        }
    }
    // C8 / C9 from named tokens
    let var_re = Regex::new(r"--([\w-]+)\s*:\s*([^;]+)").unwrap();
    let mut vars: BTreeMap<String, String> = BTreeMap::new();
    for cap in var_re.captures_iter(text) { vars.insert(cap[1].to_string(), cap[2].trim().to_string()); }
    let token_colour = |names: &[&str]| -> Option<Rgb> {
        names.iter().find_map(|n| vars.get(*n)).and_then(|v| colours_in(v).into_iter().next())
    };
    if let (Some(p), Some(a)) = (token_colour(&["primary", "brand"]), token_colour(&["accent", "secondary", "highlight", "signal"])) {
        let d = (hsl(p).0 - hsl(a).0).abs();
        if d.min(360.0 - d) < 20.0 && hsl(p).1 >= 40.0 && hsl(a).1 >= 40.0 {
            push("C8", Sev::P2, "One hue pretending to be two", "Primary and accent under 20 degrees apart are one colour.", "Give the second colour a different job and hue.", "primary and accent hues are close".into());
        }
    }
    if let (Some(bg), Some(muted)) = (token_colour(&["background", "ground", "bg"]), token_colour(&["muted", "muted-foreground", "text-muted", "subtle"])) {
        let ratio = contrast(muted, bg);
        if ratio < 4.5 {
            push("C9", Sev::P1, "Muted text below WCAG AA", "Grey-on-grey body copy is a tell and an accessibility defect.", "Raise body contrast to 4.5:1 or better and verify with a tool.", format!("muted on ground is {ratio:.2}:1"));
        }
    }
    // L9 stock section order
    let sections = [
        r"(?i)<h1\b", r"(?i)trusted by|used by|loved by", r"(?i)features|everything you need",
        r"(?i)how it works", r"(?i)testimonial|what (our )?(customers|users) say",
        r"(?i)per month|pricing", r"(?i)\bfaq\b|frequently asked",
        r"(?i)ready to (get started|start)|start (your )?free", r"(?i)<footer\b",
    ];
    let present = sections.iter().filter(|p| Regex::new(p).unwrap().is_match(text)).count();
    if present >= 6 {
        push("L9", Sev::P1, "Cookie-cutter section order", "Hero, logos, features, stats, pricing, FAQ, CTA, footer whatever the product.", "Order sections by what this audience needs to decide; run the silhouette test.", format!("{present} of 9 stock sections present"));
    }
    // Absence checks, only on self-contained pages
    let is_page = lower.contains("<html") || lower.contains("<body");
    if is_page && (lower.contains("animation") || lower.contains("transition") || lower.contains("animate-")) && !lower.contains("prefers-reduced-motion") {
        push("M6", Sev::P1, "Motion ignores reduced-motion", "Part of the quality floor generated pages skip.", "Wrap non-essential motion in a reduced-motion media query.", "animation present, no prefers-reduced-motion".into());
    }
    if is_page && !lower.contains("focus-visible") && !lower.contains(":focus") {
        push("K7", Sev::P1, "No visible keyboard focus", "The happy path rendered; the states a craftsperson builds are missing.", "Add hover, focus-visible, active and disabled states.", "no focus style in page".into());
    }
    // T7 declared but never shipped (self-contained pages)
    if is_page {
        let loaded: BTreeSet<String> = Regex::new(r"(?i)family=([^&\x22':]+)").unwrap()
            .captures_iter(text).map(|c| c[1].replace('+', " ").to_lowercase()).collect();
        let system = ["serif", "sans-serif", "monospace", "system-ui", "-apple-system", "arial", "georgia", "helvetica", "verdana", "tahoma", "inherit"];
        let ff = Regex::new(r"(?i)font-family:\s*[\x22']?([^\x22',;}{]+)").unwrap();
        let mut reported: BTreeSet<String> = BTreeSet::new();
        for cap in ff.captures_iter(text) {
            let face = cap[1].trim().to_lowercase();
            if face.is_empty() || face.starts_with("var(") || system.contains(&face.as_str()) { continue; }
            if loaded.iter().any(|l| face.starts_with(l)) { continue; }
            if lower.contains("@font-face") { continue; }
            if reported.insert(face.clone()) {
                out.push(Finding { file: file.to_string(), line: line_of(text, cap.get(0).unwrap().start()), id: "T7", sev: Sev::P1,
                    name: "Typeface declared but never shipped", why: "Visitors see the fallback; declaring is not shipping.",
                    fix: "Ship the font files or choose a platform face.", hits: 1, note: face });
            }
        }
    }
}

fn scan_file(path: &Path, display: &str, min_sev: Sev) -> Vec<Finding> {
    let Ok(bytes) = std::fs::read(path) else { return Vec::new() };
    let text = String::from_utf8_lossy(&bytes).into_owned();
    if text.contains("slop-example") { return Vec::new(); }
    let ignored = ignored_ids(&text);
    if ignored.contains("*") { return Vec::new(); }
    let mut out: Vec<Finding> = Vec::new();
    for rule in RULES {
        if rule.sev > min_sev || ignored.contains(rule.id) { continue; }
        let mut hits: Vec<usize> = Vec::new();
        for pat in rule.patterns {
            if let Ok(re) = Regex::new(pat) {
                for m in re.find_iter(&text) { hits.push(m.start()); }
            }
        }
        hits.sort_unstable();
        hits.dedup();
        let lines: Vec<&str> = text.lines().collect();
        hits.retain(|&h| !line_ignored(&lines, line_of(&text, h), rule.id));
        if hits.len() >= rule.min_hits {
            let line = line_of(&text, hits[0]);
            out.push(Finding { file: display.to_string(), line, id: rule.id, sev: rule.sev,
                name: rule.name, why: rule.why, fix: rule.fix, hits: hits.len(), note: String::new() });
        }
    }
    let mut special = Vec::new();
    special_checks(display, &text, &mut special);
    for f in special {
        if f.sev <= min_sev && !ignored.contains(f.id) { out.push(f); }
    }
    out.sort_by_key(|f| (f.sev, f.line));
    out
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn main() -> ExitCode {
    // Die quietly on SIGPIPE (e.g. `sansgloss . | head`) instead of panicking.
    #[cfg(unix)]
    unsafe {
        extern "C" { fn signal(signum: i32, handler: usize) -> usize; }
        signal(13, 0); // SIGPIPE, SIG_DFL
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut json = false;
    let mut include_examples = false;
    let mut min_sev = Sev::P2;
    let mut paths: Vec<PathBuf> = Vec::new();
    for arg in &args {
        match arg.as_str() {
            "--json" => json = true,
            "--include-examples" => include_examples = true,
            "--rules" => {
                println!("{} pattern rules + colour/absence checks (SD1 SD2 SD9 C8 C9 C10 L9 T7 K7 M6)", RULES.len());
                for r in RULES { println!("{} {} {}", r.id, r.sev.label(), r.name); }
                return ExitCode::from(0);
            }
            "--help" | "-h" => {
                println!("sansgloss: scan frontend/admin code for generic AI-design defaults\n\nUsage: sansgloss [--json] [--min=P0|P1|P2] [--include-examples] [files or folders]\nExit: 0 = no P0/P1, 2 = P0/P1 found, 1 = error.\nKeep a deliberate choice: sansgloss-ignore: SD1 on or above the line,\nor sansgloss-ignore-file: SD1, SD4 anywhere in the file.");
                return ExitCode::from(0);
            }
            a if a.starts_with("--min=") => {
                min_sev = match &a[6..] {
                    "P0" => Sev::P0, "P1" => Sev::P1, "P2" => Sev::P2,
                    other => { eprintln!("sansgloss: --min must be P0, P1 or P2, got {other}"); return ExitCode::from(1); }
                };
            }
            a if a.starts_with("--") => {
                eprintln!("sansgloss: unknown option: {a} (try --help)");
                return ExitCode::from(1);
            }
            a => paths.push(PathBuf::from(a)),
        }
    }
    if paths.is_empty() { paths.push(PathBuf::from(".")); }
    let mut files = Vec::new();
    for p in &paths {
        if !p.exists() { eprintln!("sansgloss: no such path: {}", p.display()); return ExitCode::from(1); }
        collect(p, include_examples, &mut files);
    }
    files.sort();
    files.dedup();

    let mut all: Vec<Finding> = Vec::new();
    let mut stacks: BTreeMap<String, BTreeSet<&'static str>> = BTreeMap::new();
    for file in &files {
        let display = file.display().to_string();
        for f in scan_file(file, &display, min_sev) {
            stacks.entry(f.file.clone()).or_default().insert(f.id);
            all.push(f);
        }
    }
    let serious = all.iter().any(|f| f.sev <= Sev::P1);

    if json {
        println!("{{\x22files_scanned\x22:{},\x22findings\x22:[", files.len());
        for (i, f) in all.iter().enumerate() {
            println!("  {{\x22file\x22:\x22{}\x22,\x22line\x22:{},\x22id\x22:\x22{}\x22,\x22severity\x22:\x22{}\x22,\x22name\x22:\x22{}\x22,\x22hits\x22:{},\x22note\x22:\x22{}\x22}}{}",
                json_escape(&f.file), f.line, f.id, f.sev.label(), json_escape(f.name), f.hits, json_escape(&f.note),
                if i + 1 < all.len() { "," } else { "" });
        }
        println!("],\x22stacks\x22:{{");
        let n = stacks.len();
        for (i, (file, ids)) in stacks.iter().enumerate() {
            println!("  \x22{}\x22:{{\x22distinct\x22:{},\x22template\x22:{}}}{}", json_escape(file), ids.len(), ids.len() >= 6, if i + 1 < n { "," } else { "" });
        }
        println!("}}}}");
    } else {
        println!("sansgloss scan: {} file(s), {} finding(s)", files.len(), all.len());
        println!("A finding is a default nobody chose, not proof a model made the page.\n");
        let mut by_file: BTreeMap<&str, Vec<&Finding>> = BTreeMap::new();
        for f in &all { by_file.entry(&f.file).or_default().push(f); }
        for (file, findings) in &by_file {
            let distinct = stacks.get(*file).map(|s| s.len()).unwrap_or(0);
            let mark = if distinct >= 6 { "  <-- stack of 6+: reads as a template" } else { "" };
            println!("{file}  ({distinct} distinct tells){mark}");
            for f in findings {
                let note = if f.note.is_empty() { String::new() } else { format!(" [{})]", f.note).replace(")]", "]") };
                println!("  {} {} line {}: {} ({} hit(s)){note}", f.sev.label(), f.id, f.line, f.name, f.hits);
                println!("      why: {}", f.why);
                println!("      fix: {}", f.fix);
            }
            println!();
        }
        if all.is_empty() { println!("No code-certain tells found. Judge the pixels too: palette weight, rhythm, structure."); }
    }
    ExitCode::from(if serious { 2 } else { 0 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn scan_str(name: &str, content: &str) -> Vec<Finding> {
        let dir = std::env::temp_dir().join("sansgloss-tests");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(content.as_bytes()).unwrap();
        scan_file(&path, name, Sev::P2)
    }
    fn ids(findings: &[Finding]) -> BTreeSet<String> { findings.iter().map(|f| f.id.to_string()).collect() }

    #[test]
    fn slop_page_is_flagged() {
        let page = r#"<!doctype html><html><head><style>
          body { font-family: Inter, sans-serif; background: #0a0a0a; }
          h1 { background: linear-gradient(135deg, #6366f1, #8b5cf6); }
        </style></head><body>
          <span class="rounded-full">✨ New: v2 is here</span>
          <h1>Elevate your workflow</h1>
          <div class="backdrop-blur rounded-2xl shadow-lg"></div>
          <div class="backdrop-blur rounded-2xl shadow-lg"></div>
          <div class="backdrop-blur rounded-2xl shadow-lg"></div>
          <p>Something went wrong. Please try again later.</p>
          <p>No projects yet. Get started by creating your first project.</p>
          <button class="bg-indigo-600">Get started →</button>
          <button>Learn more →</button>
        </body></html>"#;
        let found = ids(&scan_str("slop.html", page));
        for want in ["T1", "C1", "K3", "A3", "A2", "CP1", "C2"] {
            assert!(found.contains(want), "missing {want}, got {found:?}");
        }
    }

    #[test]
    fn deliberate_page_is_clean() {
        let page = r#"<!doctype html><html><head><style>
          :root { --ground: #f4f4f2; --ink: #1d1a16; --muted: #4a443c; --signal: #14532d; }
          body { font-family: Georgia, serif; background: var(--ground); color: var(--ink); }
          button:focus-visible { outline: 2px solid var(--signal); }
          @media (prefers-reduced-motion: reduce) { * { animation: none; } }
        </style></head><body>
          <h1>Digital products, delivered the same day</h1>
          <p>Pay by card. The download link arrives by email.</p>
          <button>See today's products</button>
        </body></html>"#;
        let findings = scan_str("clean.html", page);
        assert!(findings.is_empty(), "expected clean, got {:?}", ids(&findings));
    }

    #[test]
    fn ignore_comment_keeps_a_deliberate_choice() {
        let page = "<style>/* sansgloss-ignore-file: T1 */ body { font-family: Inter; }</style>";
        assert!(!ids(&scan_str("ignored.css", page)).contains("T1"));
    }

    #[test]
    fn colour_math_is_sane() {
        let black = parse_hex("#000000").unwrap();
        let white = parse_hex("#ffffff").unwrap();
        assert!((contrast(black, white) - 21.0).abs() < 0.1);
        let (h, s, l) = hsl(parse_hex("#d97757").unwrap());
        assert!(hue_in(h, 355.0, 28.0) && s >= 45.0 && (35.0..=68.0).contains(&l));
    }

    #[test]
    fn plain_footer_is_not_flagged() {
        let page = "<html><body><h1>Local bakery</h1><footer><p>Open weekdays.</p></footer></body></html>";
        assert!(!ids(&scan_str("footer.html", page)).contains("L8"));
        let templated = "<footer><p>Join our newsletter</p></footer>";
        assert!(ids(&scan_str("footer2.html", templated)).contains("L8"));
    }

    #[test]
    fn ignore_comment_suppresses_only_its_line() {
        let page = "<style>\n/* sansgloss-ignore: T1 */\nbody { font-family: Inter; }\nh1 { font-family: Inter; }\n</style>";
        assert!(ids(&scan_str("ignore-one.css", page)).contains("T1"));
    }

    #[test]
    fn sparkle_new_is_case_insensitive() {
        assert!(ids(&scan_str("sparkle.html", "<span>\u{2728} New feature</span>")).contains("K5"));
    }

    #[test]
    fn json_escape_handles_control_characters() {
        assert_eq!(json_escape("a\tb\u{1}c\"d"), "a\\tb\\u0001c\\\"d");
    }

    #[test]
    fn admin_tells_are_caught() {
        let page = r#"<div>AI insights</div><div>Tip of the day</div>
          <div>Getting started checklist</div>
          <p>+20.1% from last month</p><p>+12.4% from last month</p>
          <p>Acme Inc</p><p>m@example.com</p>"#;
        let found = ids(&scan_str("admin.html", page));
        assert!(found.contains("A4") && found.contains("A5") && found.contains("IM6"), "got {found:?}");
    }
}
