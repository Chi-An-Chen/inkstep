#include <libproc.h>
#include <mach/mach_time.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/resource.h>
#include <sys/time.h>
#include <time.h>
#include <unistd.h>
int main(int argc, char **argv) {
    if (argc != 4)
        return 2;
    pid_t pid = atoi(argv[1]);
    int samples = atoi(argv[2]);
    char path[PROC_PIDPATHINFO_MAXSIZE];
    mach_timebase_info_data_t info;
    mach_timebase_info(&info);
    struct rusage_info_v2 sample = {0}, previous = {0};
    setvbuf(stdout, NULL, _IOLBF, 0);
    printf("elapsed,cpu_one_core_pct,rss_MiB,physical_MiB,bytes_written\n");
    uint64_t t0 = mach_absolute_time(), t1 = t0;
    for (int i = 0; i <= samples; i++) {
        if (proc_pidpath(pid, path, sizeof(path)) <= 0 || strcmp(path, argv[3]))
            return 3;
        if (proc_pid_rusage(pid, RUSAGE_INFO_V2, (rusage_info_t *)&sample) != 0) {
            perror("rusage");
            return 4;
        }
        uint64_t t = mach_absolute_time();
        if (i > 0) {
            double elapsed = (double)(t - t0) * info.numer / info.denom * 1e-9;
            double cpu = 100. *
                         (sample.ri_user_time + sample.ri_system_time - previous.ri_user_time -
                          previous.ri_system_time) /
                         (t - t1);
            printf("%.4f,%.4f,%.3f,%.3f,%llu\n", elapsed, cpu, sample.ri_resident_size / 1048576.,
                   sample.ri_phys_footprint / 1048576.,
                   sample.ri_diskio_byteswritten - previous.ri_diskio_byteswritten);
        }
        previous = sample;
        t1 = t;
        if (i < samples)
            sleep(1);
    }
    return 0;
}
