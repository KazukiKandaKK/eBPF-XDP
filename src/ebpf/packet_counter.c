#include <linux/bpf.h>
#include <linux/if_ether.h>
#include <linux/ip.h>
#include <linux/ipv6.h>
#include <linux/in.h>
#include <bpf/bpf_helpers.h>
#include <bpf/bpf_endian.h>

struct {
    __uint(type, BPF_MAP_TYPE_PERCPU_ARRAY);
    __type(key, __u32);
    __type(value, __u64);
    __uint(max_entries, 256);
} packet_count_map SEC(".maps");

static __always_inline int parse_ipv4(void *data, __u64 nh_off, void *data_end) {
    struct iphdr *iph = data + nh_off;
    
    if (iph + 1 > data_end)
        return 0;
    
    return iph->protocol;
}

static __always_inline int parse_ipv6(void *data, __u64 nh_off, void *data_end) {
    struct ipv6hdr *ip6h = data + nh_off;
    
    if (ip6h + 1 > data_end)
        return 0;
    
    return ip6h->nexthdr;
}

SEC("xdp")
int packet_counter(struct xdp_md *ctx) {
    void *data_end = (void *)(long)ctx->data_end;
    void *data = (void *)(long)ctx->data;
    struct ethhdr *eth = data;
    __u64 nh_off;
    __u32 protocol = 0;
    __u64 *counter;
    
    nh_off = sizeof(*eth);
    if (data + nh_off > data_end)
        return XDP_PASS;
    
    __u16 h_proto = eth->h_proto;
    
    if (h_proto == bpf_htons(ETH_P_IP)) {
        protocol = parse_ipv4(data, nh_off, data_end);
    } else if (h_proto == bpf_htons(ETH_P_IPV6)) {
        protocol = parse_ipv6(data, nh_off, data_end);
    }
    
    counter = bpf_map_lookup_elem(&packet_count_map, &protocol);
    if (counter) {
        (*counter)++;
    }
    
    return XDP_PASS;
}

char _license[] SEC("license") = "GPL";