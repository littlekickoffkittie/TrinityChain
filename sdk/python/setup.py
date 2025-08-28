from setuptools import setup, find_packages

setup(
    name="trinitychain",
    version="0.1.0",
    author="TrinityChain Developers",
    author_email="dev@trinitychain.io",
    description="Python SDK for TrinityChain",
    long_description=open('README.md').read(),
    long_description_content_type="text/markdown",
    url="https://github.com/trinitychain/trinitychain-python-sdk",
    packages=find_packages(),
    install_requires=[
        "requests",
        "websockets",
        "numpy"
    ],
    classifiers=[
        "Programming Language :: Python :: 3",
        "License :: OSI Approved :: MIT License",
        "Operating System :: OS Independent",
    ],
    python_requires='>=3.6',
)
