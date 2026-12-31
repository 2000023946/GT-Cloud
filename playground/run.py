from playground.api.app.app import App


app = App()

response = app.submit_job(job_file="./workloads/hello_python/job.json")
print(response)

response = app.list_jobs()

print(response)

for job_id in response.jobs:
    logs_response = app.get_job_logs(job_id=job_id)
    print(logs_response)

    resources_response = app.get_job_resources(job_id=job_id)
    print(resources_response)

    stop_response = app.stop_job(job_id=job_id)
    print(stop_response)

