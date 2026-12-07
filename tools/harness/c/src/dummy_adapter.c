/*
 * Dummy adapter in C for testing the harness itself (Issue E05-01).
 *
 * It is NOT an implementation of the lighting specification. It implements
 * the "toy behaviour" of docs/development/harness.md section 6, identical to
 * the Rust dummy (tools/harness/src/bin/kd-harness-dummy.rs), and speaks the
 * KDH/1 line protocol on standard input/output.
 *
 * Options:
 *   --bug <wrap|ack|tick|crash>   inject one deliberate defect
 *   --caps <c1,c2,...>            override the announced capabilities
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define LINE_MAX_LEN 1024
#define TOK_LEN 64
#define MAX_FIELDS 16

enum bug { BUG_NONE, BUG_WRAP, BUG_ACK, BUG_TICK, BUG_CRASH };

struct toy {
    enum bug bug;
    int with_state;
    char mode[TOK_LEN];
    char mode_param[TOK_LEN];
    char confirmed[TOK_LEN];
    int has_pending;
    unsigned long long pending_id;
    char pending_b[TOK_LEN];
    char lux[TOK_LEN];
    unsigned long long next;
    unsigned long long start;
    unsigned long long input_deadline;
    int generated;
    unsigned long long events;
};

static void die(const char *msg, const char *detail) {
    fprintf(stderr, "dummy_adapter: %s%s\n", msg, detail);
    exit(2);
}

static unsigned long long num(const char *tok) {
    char *end = NULL;
    unsigned long long v;
    if (tok[0] < '0' || tok[0] > '9') {
        die("not a number: ", tok);
    }
    v = strtoull(tok, &end, 10);
    if (end == NULL || *end != '\0') {
        die("not a number: ", tok);
    }
    return v;
}

static void copy_tok(char *dst, const char *src) {
    if (strlen(src) >= TOK_LEN) {
        die("token too long: ", src);
    }
    strcpy(dst, src);
}

static void reply(const char *line) {
    if (printf("%s\n", line) < 0 || fflush(stdout) != 0) {
        exit(0);
    }
}

static void append_state(const struct toy *t, char *buf, size_t size) {
    size_t len = strlen(buf);
    char pid[32];
    if (!t->with_state) {
        return;
    }
    if (t->has_pending) {
        snprintf(pid, sizeof pid, "%llu", t->pending_id);
    } else {
        strcpy(pid, "-");
    }
    snprintf(buf + len, size - len, " %s %s %s %s %s %s %llu", t->mode, t->mode_param, t->confirmed, pid,
             t->has_pending ? t->pending_b : "-", t->lux, t->next);
}

static void on_event(struct toy *t, const char *seq, const char *ty, const char *arg) {
    char out[LINE_MAX_LEN];
    const char *decision = "IGNORED";
    const char *reason = "TOY_UNHANDLED";
    char command[3 * TOK_LEN] = "NO_CHANGE - -";
    int needs_arg = strcmp(ty, "REQ_MANUAL") == 0 || strcmp(ty, "ACK_OK") == 0 || strcmp(ty, "SAMPLE") == 0;

    t->events++;
    if (t->bug == BUG_CRASH && t->events == 2) {
        fprintf(stderr, "dummy_adapter: deliberate crash (--bug crash)\n");
        exit(3);
    }
    if (needs_arg && strcmp(arg, "-") == 0) {
        snprintf(out, sizeof out, "ERROR %s missing argument for %s", seq, ty);
        reply(out);
        return;
    }
    if (strcmp(ty, "REQ_MANUAL") == 0) {
        unsigned long long id = t->next;
        if (id >= 65535ULL) {
            t->next = (t->bug == BUG_WRAP) ? 0ULL : 1ULL;
        } else {
            t->next = id + 1ULL;
        }
        copy_tok(t->mode, "MANUAL");
        copy_tok(t->mode_param, arg);
        t->has_pending = 1;
        t->pending_id = id;
        copy_tok(t->pending_b, arg);
        decision = "ACCEPTED";
        reason = "OK";
        snprintf(command, sizeof command, "SET %llu %s", id, arg);
    } else if (strcmp(ty, "ACK_OK") == 0) {
        int matches = t->has_pending && t->pending_id == num(arg);
        if (matches || t->bug == BUG_ACK) {
            if (t->has_pending) {
                copy_tok(t->confirmed, t->pending_b);
                t->has_pending = 0;
            }
            decision = "ACCEPTED";
            reason = "ACK_CONFIRMED";
        } else {
            decision = "IGNORED";
            reason = "STALE_OR_DUPLICATE_ACK";
        }
    } else if (strcmp(ty, "SAMPLE") == 0) {
        copy_tok(t->lux, arg);
        decision = "ACCEPTED";
        reason = "OK";
    }
    snprintf(out, sizeof out, "RESULT %s %s %s %s", seq, decision, reason, command);
    append_state(t, out, sizeof out);
    reply(out);
}

static void on_tick(struct toy *t, const char *seq, unsigned long long now) {
    char out[LINE_MAX_LEN];
    unsigned long long t_eff = (t->bug == BUG_TICK) ? now + 1ULL : now;
    if (!t->generated && t_eff >= t->start + t->input_deadline) {
        t->generated = 1;
        snprintf(out, sizeof out, "GENERATED %s 1 INPUT_TIMEOUT -", seq);
    } else {
        snprintf(out, sizeof out, "GENERATED %s 0", seq);
    }
    reply(out);
}

static int split(char *line, char **f) {
    int n = 0;
    char *p = line;
    while (n < MAX_FIELDS) {
        f[n++] = p;
        p = strchr(p, ' ');
        if (p == NULL) {
            break;
        }
        *p++ = '\0';
    }
    return (p == NULL) ? n : -1;
}

int main(int argc, char **argv) {
    static struct toy t;
    char caps[256] = "decision,deadline,state,inject,wide";
    char hello[512] = "KDH 1 dummy-c";
    char line[LINE_MAX_LEN];
    char *f[MAX_FIELDS];
    char *c;
    int i;

    for (i = 1; i < argc; i += 2) {
        if (i + 1 >= argc) {
            die("missing value for ", argv[i]);
        }
        if (strcmp(argv[i], "--bug") == 0) {
            if (strcmp(argv[i + 1], "wrap") == 0) {
                t.bug = BUG_WRAP;
            } else if (strcmp(argv[i + 1], "ack") == 0) {
                t.bug = BUG_ACK;
            } else if (strcmp(argv[i + 1], "tick") == 0) {
                t.bug = BUG_TICK;
            } else if (strcmp(argv[i + 1], "crash") == 0) {
                t.bug = BUG_CRASH;
            } else {
                die("unknown bug ", argv[i + 1]);
            }
        } else if (strcmp(argv[i], "--caps") == 0) {
            if (strlen(argv[i + 1]) >= sizeof caps) {
                die("capabilities too long", "");
            }
            strcpy(caps, argv[i + 1]);
        } else {
            die("unknown argument ", argv[i]);
        }
    }

    /* The capability list is comma separated on the command line and space
     * separated in the hello line. */
    for (c = strtok(caps, ","); c != NULL; c = strtok(NULL, ",")) {
        if (strlen(hello) + strlen(c) + 2 > sizeof hello) {
            die("capabilities too long", "");
        }
        strcat(hello, " ");
        strcat(hello, c);
        if (strcmp(c, "state") == 0) {
            t.with_state = 1;
        }
    }
    copy_tok(t.mode, "OFF");
    copy_tok(t.mode_param, "-");
    copy_tok(t.confirmed, "-");
    copy_tok(t.lux, "-");
    t.next = 1ULL;
    reply(hello);

    while (fgets(line, sizeof line, stdin) != NULL) {
        size_t len = strlen(line);
        int n;
        if (len > 0 && line[len - 1] == '\n') {
            line[--len] = '\0';
        } else if (!feof(stdin)) {
            die("request line too long", "");
        }
        if (len > 0 && line[len - 1] == '\r') {
            line[--len] = '\0';
        }
        n = split(line, f);
        if (n < 1) {
            die("too many fields", "");
        }
        if (n == 3 && strcmp(f[0], "BEGIN") == 0 && strcmp(f[1], "decision") == 0) {
            reply("OK");
        } else if (n == 6 && strcmp(f[0], "BEGIN") == 0 && strcmp(f[1], "deadline") == 0) {
            t.start = num(f[3]);
            t.input_deadline = num(f[4]);
            reply("OK");
        } else if (n == 8 && strcmp(f[0], "INIT") == 0) {
            copy_tok(t.mode, f[1]);
            copy_tok(t.mode_param, f[2]);
            copy_tok(t.confirmed, f[3]);
            if (strcmp(f[4], "-") == 0) {
                t.has_pending = 0;
            } else {
                t.has_pending = 1;
                t.pending_id = num(f[4]);
                copy_tok(t.pending_b, f[5]);
            }
            copy_tok(t.lux, f[6]);
            t.next = num(f[7]);
            reply("OK");
        } else if (n == 4 && strcmp(f[0], "EVENT") == 0) {
            on_event(&t, f[1], f[2], f[3]);
        } else if (n == 8 && strcmp(f[0], "NOTIFY") == 0) {
            char out[LINE_MAX_LEN];
            snprintf(out, sizeof out, "OK %s", f[1]);
            reply(out);
        } else if (n == 3 && strcmp(f[0], "TICK") == 0) {
            on_tick(&t, f[1], num(f[2]));
        } else if (n == 1 && strcmp(f[0], "END") == 0) {
            return 0;
        } else {
            die("unexpected request: ", f[0]);
        }
    }
    return 0;
}
